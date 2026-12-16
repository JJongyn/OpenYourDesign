#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
use base64::{engine::general_purpose::STANDARD, Engine};
use oyd_library::{Asset, Changes, Collection, Library, Revision};
use serde::Serialize;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

struct Root(PathBuf);
type Reply<T> = Result<T, String>;

async fn work<T: Send + 'static>(
    root: PathBuf,
    job: impl FnOnce(Library) -> anyhow::Result<T> + Send + 'static,
) -> Reply<T> {
    tauri::async_runtime::spawn_blocking(move || job(Library::open(root)?))
        .await
        .map_err(|_| "Local operation interrupted".to_owned())?
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list(
    root: State<'_, Root>,
    query: String,
    scope: String,
    design_type: Option<String>,
    color: Option<String>,
    offset: Option<u32>,
) -> Reply<Vec<Asset>> {
    work(root.0.clone(), move |lib| {
        lib.search(
            &query,
            &scope,
            1000,
            offset.unwrap_or(0),
            design_type.as_deref().unwrap_or(""),
            color.as_deref().unwrap_or(""),
        )
    })
    .await
}
#[tauri::command]
async fn collections(root: State<'_, Root>) -> Reply<Vec<Collection>> {
    work(root.0.clone(), |lib| lib.collections()).await
}
#[tauri::command]
async fn add_collection(root: State<'_, Root>, name: String) -> Reply<Collection> {
    work(root.0.clone(), move |lib| lib.create_collection(&name)).await
}
#[tauri::command]
async fn rename_collection(root: State<'_, Root>, id: String, name: String) -> Reply<Collection> {
    work(root.0.clone(), move |mut lib| {
        lib.rename_collection(&id, &name)
    })
    .await
}
#[tauri::command]
async fn delete_collection(root: State<'_, Root>, id: String) -> Reply<()> {
    work(root.0.clone(), move |mut lib| lib.delete_collection(&id)).await
}
#[tauri::command]
async fn empty_trash(root: State<'_, Root>) -> Reply<usize> {
    work(root.0.clone(), |mut lib| lib.empty_trash()).await
}
#[tauri::command]
async fn import_pack(app: AppHandle, root: State<'_, Root>) -> Reply<Option<Asset>> {
    let (send, recv) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_title("Choose a Design Pack folder")
        .pick_folder(move |path| {
            let _ = send.send(path);
        });
    let Some(path) = recv.await.map_err(|_| "Folder picker interrupted")? else {
        return Ok(None);
    };
    let folder = path
        .into_path()
        .map_err(|_| "Choose a local Design Pack folder")?;
    work(root.0.clone(), move |mut lib| {
        oyd_library::portable::import_pack(&mut lib, &folder).map(Some)
    })
    .await
}
#[tauri::command]
async fn thumb(root: State<'_, Root>, id: String) -> Reply<Option<String>> {
    work(root.0.clone(), move |lib| {
        Ok(lib
            .thumbnail(&id)?
            .map(|bytes| format!("data:image/png;base64,{}", STANDARD.encode(bytes))))
    })
    .await
}
#[tauri::command]
async fn import_encoded(
    root: State<'_, Root>,
    title: String,
    encoded: String,
    source_url: Option<String>,
) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| {
        if encoded.len() > oyd_library::MAX_BYTES.div_ceil(3) * 4 {
            anyhow::bail!("Image exceeds the 30 MiB limit");
        }
        let bytes = STANDARD.decode(encoded)?;
        let source_url = source_url
            .map(|url| oyd_library::policy::capture_url(&url).map(|url| url.to_string()))
            .transpose()?;
        let asset = lib.import_image(&title, &bytes)?;
        if source_url.is_some() {
            lib.update(
                &asset.id,
                Changes {
                    source_url,
                    ..Changes::default()
                },
            )
        } else {
            Ok(asset)
        }
    })
    .await
}
#[tauri::command]
async fn pick_images(app: AppHandle, root: State<'_, Root>) -> Reply<Vec<Result<Asset, String>>> {
    let (send, recv) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .add_filter("Design images", &["png", "jpg", "jpeg", "webp"])
        .pick_files(move |paths| {
            let _ = send.send(paths);
        });
    let paths = recv
        .await
        .map_err(|_| "File picker interrupted")?
        .unwrap_or_default();
    work(root.0.clone(), move |mut lib| {
        Ok(paths
            .into_iter()
            .map(|path| {
                let path = path
                    .into_path()
                    .map_err(|_| "Choose a local image file".to_owned())?;
                lib.import_path(&path).map_err(|e| e.to_string())
            })
            .collect())
    })
    .await
}
#[tauri::command]
async fn update(root: State<'_, Root>, id: String, changes: Changes) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| lib.update(&id, changes)).await
}
#[tauri::command]
async fn open_website(url: String) -> Reply<()> {
    let url = url.trim();
    if !url.starts_with("https://") || url.chars().any(char::is_whitespace) {
        return Err("Enter an HTTPS URL".into());
    }
    let status = std::process::Command::new("open")
        .arg(url)
        .status()
        .map_err(|error| error.to_string())?;
    if !status.success() {
        return Err("The browser could not be opened.".into());
    }
    Ok(())
}

#[tauri::command]
async fn save_link(root: State<'_, Root>, title: String, url: String) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| lib.save_link(&title, &url)).await
}

fn capture_tools(app: &AppHandle) -> Result<(std::path::PathBuf, std::path::PathBuf), String> {
    let node = [
        "/opt/homebrew/bin/node",
        "/usr/local/bin/node",
        "/usr/bin/node",
    ]
    .into_iter()
    .map(std::path::PathBuf::from)
    .find(|path| path.is_file())
    .ok_or_else(|| "Node was not found, so the page cannot be opened.".to_owned())?;
    let worker = if cfg!(debug_assertions) {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../workers/web-capture/public.mjs")
    } else {
        app.path()
            .resource_dir()
            .map_err(|error| error.to_string())?
            .join("resources/web-capture/public.mjs")
    };
    let worker = worker
        .canonicalize()
        .map_err(|_| "The Chrome capture worker is not available in this build.".to_owned())?;
    Ok((node, worker))
}

#[tauri::command]
async fn capture_page(app: AppHandle, root: State<'_, Root>, url: String) -> Reply<Asset> {
    let url = url.trim().to_owned();
    if !url.starts_with("https://") || url.chars().any(char::is_whitespace) {
        return Err("Enter an HTTPS URL".into());
    }
    let (node, worker) = capture_tools(&app)?;
    work(root.0.clone(), move |mut lib| {
        Ok(oyd_library::web::capture_public(
            &mut lib,
            &node,
            &worker,
            &url,
            false,
            &std::sync::atomic::AtomicBool::new(false),
        )?
        .asset)
    })
    .await
}
#[tauri::command]
async fn revise(
    root: State<'_, Root>,
    id: String,
    summary: String,
    prompt: String,
) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| {
        lib.revise(&id, &summary, &prompt, "manual")
    })
    .await
}
#[tauri::command]
async fn history(root: State<'_, Root>, id: String) -> Reply<Vec<Revision>> {
    work(root.0.clone(), move |lib| lib.history(&id)).await
}
fn export_directory() -> Option<PathBuf> {
    let home = std::env::var_os("HOME")?;
    let downloads = PathBuf::from(home).join("Downloads");
    downloads.is_dir().then_some(downloads)
}

async fn choose_export_path(app: &AppHandle, filename: &str) -> Reply<Option<PathBuf>> {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
    let (send, recv) = tokio::sync::oneshot::channel();
    let mut dialog = app
        .dialog()
        .file()
        .set_file_name(filename)
        .set_can_create_directories(true)
        .set_title("Export");
    if let Some(window) = app.get_webview_window("main") {
        dialog = dialog.set_parent(&window);
    }
    if let Some(directory) = export_directory() {
        dialog = dialog.set_directory(directory);
    }
    dialog.save_file(move |path| {
        let _ = send.send(path);
    });
    let Some(path) = recv.await.map_err(|_| "Save dialog interrupted")? else {
        return Ok(None);
    };
    path.into_path()
        .map(Some)
        .map_err(|_| "Choose a local export destination".to_owned())
}

#[tauri::command]
async fn export(
    app: AppHandle,
    root: State<'_, Root>,
    id: String,
    format: String,
    domain: Option<String>,
    scope: Option<String>,
) -> Reply<bool> {
    let filename = match format.as_str() {
        "pack" => "Design Pack",
        "design-md" => "DESIGN.md",
        "tokens" => "tokens.json",
        "prompt" => "prompt.txt",
        "my-style" => "MY_STYLE.md",
        _ => return Err("Unknown export format".into()),
    };
    let Some(path) = choose_export_path(&app, filename).await? else {
        return Ok(false);
    };
    if format == "my-style" {
        work(root.0.clone(), move |lib| {
            let selected_domain = domain.as_deref().unwrap_or("global");
            let selected_scope = scope.as_deref().unwrap_or("global");
            let profile = lib.style_profile(selected_domain, selected_scope, false)?;
            oyd_library::write_new(
                &path,
                oyd_library::style::render_markdown(&profile).as_bytes(),
            )
        })
        .await?;
        return Ok(true);
    }
    work(root.0.clone(), move |lib| {
        let asset = lib.get(&id, false)?;
        if format == "pack" {
            oyd_library::portable::pack(&lib, &asset, &path)
        } else {
            oyd_library::write_new(&path, oyd_library::render(&asset, &format)?.as_bytes())
        }
    })
    .await?;
    Ok(true)
}
#[tauri::command]
fn library_path(root: State<'_, Root>) -> String {
    root.0.display().to_string()
}

#[tauri::command]
async fn providers() -> Reply<Vec<oyd_library::providers::ProviderStatus>> {
    tauri::async_runtime::spawn_blocking(oyd_library::providers::refresh_status)
        .await
        .map_err(|_| "Provider status check was interrupted".to_owned())
}
#[tauri::command]
async fn provider_models() -> Reply<Vec<oyd_library::providers::ProviderModel>> {
    tauri::async_runtime::spawn_blocking(oyd_library::providers::models)
        .await
        .map_err(|_| "Model list check was interrupted".to_owned())
}
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuthUpdate {
    provider: String,
    status: String,
    verification_url: Option<String>,
    user_code: Option<String>,
}

fn emit_auth(
    app: &AppHandle,
    provider: &str,
    status: &str,
    url: Option<String>,
    code: Option<String>,
) {
    let _ = app.emit(
        "oyd-auth",
        AuthUpdate {
            provider: provider.to_owned(),
            status: status.to_owned(),
            verification_url: url,
            user_code: code,
        },
    );
}

fn open_external_url(url: &str) -> Reply<()> {
    let parsed = url::Url::parse(url).map_err(|_| "Invalid sign-in URL".to_owned())?;
    let host = parsed.host_str().unwrap_or_default();
    let allowed = (host == "auth.openai.com" && parsed.path() == "/codex/device")
        || (host == "claude.ai" && parsed.path().starts_with("/oauth/authorize"))
        || (host == "console.anthropic.com" && parsed.path().contains("oauth"));
    if parsed.scheme() != "https" || !allowed {
        return Err("The sign-in provider returned an unsupported URL".into());
    }
    let status = Command::new("open")
        .arg(url)
        .status()
        .map_err(|e| e.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Could not open the sign-in page".into())
    }
}

fn copy_device_code(code: &str) -> Reply<()> {
    let mut child = Command::new("pbcopy")
        .stdin(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    use std::io::Write;
    child
        .stdin
        .take()
        .ok_or("Clipboard is unavailable")?
        .write_all(code.as_bytes())
        .map_err(|e| e.to_string())?;
    if child.wait().map_err(|e| e.to_string())?.success() {
        Ok(())
    } else {
        Err("Could not copy the device code".into())
    }
}

fn parse_auth_line(line: &str, expect_code: &mut bool) -> (Option<String>, Option<String>) {
    let mut plain = String::new();
    let mut escape = false;
    for character in line.chars() {
        if escape {
            if character == 'm' {
                escape = false;
            }
        } else if character == '\u{1b}' {
            escape = true;
        } else {
            plain.push(character);
        }
    }
    let url = plain.split_whitespace().find_map(|part| {
        let candidate = part.trim_matches(|c: char| {
            !c.is_ascii_alphanumeric()
                && c != ':'
                && c != '/'
                && c != '?'
                && c != '&'
                && c != '='
                && c != '.'
                && c != '-'
                && c != '_'
                && c != '%'
        });
        (candidate.starts_with("https://")
            && (candidate.contains("auth.openai.com/codex/device")
                || candidate.contains("claude.ai/oauth/authorize")
                || candidate.contains("console.anthropic.com")))
        .then(|| candidate.to_owned())
    });
    let lower = plain.to_lowercase();
    if lower.contains("one-time code")
        || lower.contains("device code")
        || lower.contains("enter this code")
    {
        *expect_code = true;
    }
    let code = if *expect_code {
        plain
            .split_whitespace()
            .map(|token| token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-'))
            .find(|token| {
                token.len() >= 6
                    && token.len() <= 20
                    && token.contains('-')
                    && token
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '-')
            })
            .map(str::to_owned)
    } else {
        None
    };
    if code.is_some() {
        *expect_code = false;
    }
    (url, code)
}

fn read_auth_output<R: std::io::Read + Send + 'static>(
    stream: R,
    app: AppHandle,
    provider: String,
    details: Arc<Mutex<(bool, bool)>>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        for line in BufReader::new(stream).lines().map_while(Result::ok) {
            let (url, code) = {
                let mut state = details
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                let mut expecting = state.0;
                let (url, code) = parse_auth_line(&line, &mut expecting);
                state.0 = expecting;
                (url.filter(|_| !state.1), code)
            };
            if let Some(url) = url {
                if open_external_url(&url).is_ok() {
                    if let Ok(mut state) = details.lock() {
                        state.1 = true;
                    }
                    emit_auth(&app, &provider, "browser_opened", Some(url), None);
                }
            }
            if let Some(code) = code {
                let copied = copy_device_code(&code).is_ok();
                emit_auth(
                    &app,
                    &provider,
                    if copied {
                        "code_ready"
                    } else {
                        "code_copy_failed"
                    },
                    None,
                    Some(code),
                );
            }
        }
    })
}

#[cfg(test)]
mod auth_tests {
    use super::parse_auth_line;

    #[test]
    fn parses_codex_device_link_and_one_time_code() {
        let mut expecting_code = false;
        let (url, code) = parse_auth_line(
            "   https://auth.openai.com/codex/device",
            &mut expecting_code,
        );
        assert_eq!(url.as_deref(), Some("https://auth.openai.com/codex/device"));
        assert_eq!(code, None);

        let (_, code) = parse_auth_line(
            "Enter this one-time code (expires soon)",
            &mut expecting_code,
        );
        assert_eq!(code, None);
        let (_, code) = parse_auth_line("\u{1b}[94mABCD-EFGH\u{1b}[0m", &mut expecting_code);
        assert_eq!(code.as_deref(), Some("ABCD-EFGH"));
    }

    #[test]
    fn ignores_untrusted_urls_and_unlabeled_codes() {
        let mut expecting_code = false;
        assert_eq!(
            parse_auth_line("https://evil.example/codex/device", &mut expecting_code).0,
            None
        );
        assert_eq!(parse_auth_line("ABCD-EFGH", &mut expecting_code).1, None);
    }
}

#[tauri::command]
fn provider_login(app: AppHandle, provider: String) -> Reply<()> {
    let (name, args): (&str, &[&str]) = match provider.as_str() {
        "codex" => ("codex", &["login", "--device-auth"]),
        "claude" => ("claude", &["auth", "login", "--claudeai"]),
        _ => return Err("Choose Codex or Claude Code sign-in".into()),
    };
    let executable = oyd_library::providers::find_executable(name)
        .ok_or_else(|| format!("{name} was not found on this Mac"))?;
    let mut child = Command::new(executable)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("Could not start {name} sign-in: {error}"))?;
    emit_auth(&app, &provider, "started", None, None);
    let stdout = child
        .stdout
        .take()
        .ok_or("Could not read sign-in response")?;
    let stderr = child
        .stderr
        .take()
        .ok_or("Could not read sign-in response")?;
    let details = Arc::new(Mutex::new((false, false)));
    let stdout_thread = read_auth_output(stdout, app.clone(), provider.clone(), details.clone());
    let stderr_thread = read_auth_output(stderr, app.clone(), provider.clone(), details);
    std::thread::spawn(move || {
        let status = child.wait().map(|exit| exit.success()).unwrap_or(false);
        let _ = stdout_thread.join();
        let _ = stderr_thread.join();
        emit_auth(
            &app,
            &provider,
            if status { "complete" } else { "failed" },
            None,
            None,
        );
    });
    Ok(())
}
#[tauri::command]
fn open_auth_url(url: String) -> Reply<()> {
    open_external_url(&url)
}
#[tauri::command]
fn provider_plan(provider: String, model: String) -> oyd_library::providers::AnalysisPlan {
    oyd_library::providers::execution_plan(&provider, &model)
}
#[tauri::command]
fn store_key(provider: String, secret: String) -> Reply<()> {
    oyd_library::providers::store_key(&provider, &secret).map_err(|e| e.to_string())
}
#[tauri::command]
fn remove_key(provider: String) -> Reply<()> {
    oyd_library::providers::remove_key(&provider).map_err(|e| e.to_string())
}
#[tauri::command]
async fn set_default_provider(root: State<'_, Root>, provider: String) -> Reply<()> {
    work(root.0.clone(), move |mut lib| {
        lib.put_setting("default_provider", &provider)
    })
    .await
}
#[tauri::command]
async fn measure(root: State<'_, Root>, id: String) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| {
        oyd_library::intelligence::apply_measured(&mut lib, &id)
    })
    .await
}
#[tauri::command]
async fn analyze_live(
    app: AppHandle,
    root: State<'_, Root>,
    id: String,
    provider: String,
    model: String,
    approved: bool,
) -> Reply<Asset> {
    let browser_paths = if provider == "codex" {
        Some(capture_tools(&app)?)
    } else {
        None
    };
    work(root.0.clone(), move |mut lib| {
        let paths = browser_paths
            .as_ref()
            .map(|(node, worker)| (node.as_path(), worker.as_path()));
        oyd_library::providers::run_analysis_with_browser(
            &mut lib,
            &id,
            &provider,
            &model,
            approved,
            &std::sync::atomic::AtomicBool::new(false),
            paths,
        )
    })
    .await
}
#[tauri::command]
async fn jobs(root: State<'_, Root>) -> Reply<Vec<oyd_library::jobs::Job>> {
    work(root.0.clone(), |lib| lib.jobs()).await
}
#[tauri::command]
async fn restore_revision(root: State<'_, Root>, id: String, revision: String) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| {
        lib.restore_revision(&id, &revision)
    })
    .await
}
#[tauri::command]
async fn purge(root: State<'_, Root>, id: String) -> Reply<()> {
    work(root.0.clone(), move |mut lib| lib.purge(&id)).await
}
#[tauri::command]
async fn render_text(root: State<'_, Root>, id: String, format: String) -> Reply<String> {
    work(root.0.clone(), move |lib| {
        let asset = lib.get(&id, false)?;
        oyd_library::render(&asset, &format)
    })
    .await
}
#[tauri::command]
async fn design_kits(root: State<'_, Root>) -> Reply<Vec<oyd_library::kits::Kit>> {
    work(root.0.clone(), |lib| lib.kits()).await
}
#[tauri::command]
async fn create_kit(
    root: State<'_, Root>,
    name: String,
    members: Vec<oyd_library::kits::KitMember>,
    overrides: std::collections::BTreeMap<String, String>,
) -> Reply<oyd_library::kits::Kit> {
    work(root.0.clone(), move |mut lib| {
        lib.create_kit(&name, &members, overrides)
    })
    .await
}
#[tauri::command]
async fn recompose_kit(
    root: State<'_, Root>,
    id: String,
    overrides: std::collections::BTreeMap<String, String>,
) -> Reply<oyd_library::kits::Kit> {
    work(root.0.clone(), move |mut lib| {
        lib.recompose_kit(&id, overrides)
    })
    .await
}
#[tauri::command]
async fn delete_kit(root: State<'_, Root>, id: String) -> Reply<()> {
    work(root.0.clone(), move |mut lib| lib.delete_kit(&id)).await
}
#[tauri::command]
async fn export_kit(
    app: AppHandle,
    root: State<'_, Root>,
    id: String,
    format: String,
) -> Reply<bool> {
    let (filename, key) = match format.as_str() {
        "design-md" => ("DESIGN.md", "design_md"),
        "prompt" => ("prompt.txt", "prompt"),
        "tokens" => ("tokens.json", "tokens"),
        _ => return Err("Unknown export format".into()),
    };
    let Some(path) = choose_export_path(&app, filename).await? else {
        return Ok(false);
    };
    work(root.0.clone(), move |lib| {
        let kit = lib.kit(&id)?;
        let text = match &kit.output[key] {
            serde_json::Value::String(text) => text.clone(),
            other => serde_json::to_string_pretty(other)?,
        };
        oyd_library::write_new(&path, text.as_bytes())
    })
    .await?;
    Ok(true)
}
#[tauri::command]
async fn mcp_snippet(
    root: State<'_, Root>,
    client: String,
    server: String,
    collection: String,
) -> Reply<String> {
    work(root.0.clone(), move |lib| {
        if !lib.collections()?.iter().any(|item| item.id == collection) {
            anyhow::bail!("Collection not found");
        }
        let binary = if server == "oyd-mcp" {
            oyd_library::providers::app_tool("oyd-mcp")
                .map(|path| path.display().to_string())
                .ok_or_else(|| anyhow::anyhow!("oyd-mcp is not in this app bundle"))?
        } else {
            server
        };
        oyd_library::providers::mcp_snippet(
            &client,
            &binary,
            &lib.root.display().to_string(),
            &collection,
        )
    })
    .await
}

#[derive(serde::Serialize)]
struct BundleReady {
    path: String,
    command: String,
}

#[tauri::command]
async fn analysis_bundle(
    app: AppHandle,
    root: State<'_, Root>,
    id: String,
) -> Reply<Option<BundleReady>> {
    let (send, recv) = tokio::sync::oneshot::channel();
    app.dialog().file().pick_folder(move |path| {
        let _ = send.send(path);
    });
    let Some(path) = recv.await.map_err(|_| "Bundle dialog interrupted")? else {
        return Ok(None);
    };
    let folder = path.into_path().map_err(|_| "Choose a local folder")?;
    let dest = folder.join(format!(
        "oyd-analysis-{}",
        id.chars().take(8).collect::<String>()
    ));
    let ready = dest.clone();
    work(root.0.clone(), move |lib| {
        oyd_library::intelligence::write_analysis_bundle(&lib, &id, &dest)
    })
    .await?;
    Ok(Some(BundleReady {
        command: oyd_library::connect::analysis_command(&ready),
        path: ready.display().to_string(),
    }))
}

#[tauri::command]
async fn reveal_folder(path: String) -> Reply<()> {
    let path = std::path::PathBuf::from(path);
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if !path.is_absolute() || !path.is_dir() || !name.starts_with("oyd-analysis-") {
        return Err("Choose an OpenYourDesign analysis folder".into());
    }
    let status = std::process::Command::new("open")
        .arg(&path)
        .status()
        .map_err(|error| error.to_string())?;
    if !status.success() {
        return Err("The analysis folder could not be opened".into());
    }
    Ok(())
}

#[tauri::command]
async fn import_bundle_result(
    root: State<'_, Root>,
    id: String,
    directory: String,
) -> Reply<Asset> {
    let directory = std::path::PathBuf::from(directory);
    let name = directory
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if !directory.is_absolute() || !name.starts_with("oyd-analysis-") {
        return Err("Choose an OpenYourDesign analysis folder".into());
    }
    let document = std::fs::read_to_string(directory.join("result.json"))
        .map_err(|_| "result.json is not in that folder yet".to_owned())?;
    work(root.0.clone(), move |mut lib| {
        oyd_library::intelligence::import_model_json(
            &mut lib,
            &id,
            &document,
            oyd_library::intelligence::ImportedRun {
                model: "UNKNOWN",
                duration: "UNKNOWN",
                usage: "UNKNOWN",
            },
        )
    })
    .await
}

#[tauri::command]
async fn shares(root: State<'_, Root>) -> Reply<Vec<oyd_library::Share>> {
    work(root.0.clone(), |lib| lib.shares()).await
}

#[tauri::command]
async fn set_share(
    root: State<'_, Root>,
    id: String,
    shared: bool,
    preview: bool,
) -> Reply<Vec<oyd_library::Share>> {
    work(root.0.clone(), move |mut lib| {
        lib.set_share(&id, shared, preview)?;
        lib.shares()
    })
    .await
}

#[tauri::command]
async fn save_contract(
    root: State<'_, Root>,
    id: String,
    rules: Vec<serde_json::Value>,
) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| {
        oyd_library::intelligence::save_contract(&mut lib, &id, &rules)
    })
    .await
}

#[tauri::command]
async fn prepare_analysis(
    root: State<'_, Root>,
    ids: Vec<String>,
    edge: Option<String>,
) -> Reply<Vec<oyd_library::analysis::AnalysisTask>> {
    work(root.0.clone(), move |mut lib| {
        lib.prepare_many_sized(&ids, edge.as_deref().unwrap_or("original"))
    })
    .await
}

#[tauri::command]
async fn authorize_analysis(
    root: State<'_, Root>,
    id: String,
) -> Reply<oyd_library::analysis::AnalysisTask> {
    work(root.0.clone(), move |mut lib| lib.authorize_analysis(&id)).await
}

#[tauri::command]
async fn cancel_analysis(
    root: State<'_, Root>,
    id: String,
) -> Reply<oyd_library::analysis::AnalysisTask> {
    work(root.0.clone(), move |mut lib| lib.cancel_analysis(&id)).await
}

#[tauri::command]
async fn reject_analysis(
    root: State<'_, Root>,
    id: String,
) -> Reply<oyd_library::analysis::AnalysisTask> {
    work(root.0.clone(), move |mut lib| lib.reject_analysis(&id)).await
}

#[tauri::command]
async fn accept_analysis(root: State<'_, Root>, id: String, selected: Vec<String>) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| {
        lib.accept_analysis(&id, &selected)
    })
    .await
}

#[tauri::command]
async fn analysis_tasks(root: State<'_, Root>) -> Reply<Vec<oyd_library::analysis::AnalysisTask>> {
    work(root.0.clone(), |lib| lib.analysis_tasks()).await
}

#[tauri::command]
async fn analysis_review(
    root: State<'_, Root>,
    id: String,
) -> Reply<oyd_library::analysis::AnalysisReview> {
    work(root.0.clone(), move |lib| lib.analysis_review(&id)).await
}

#[tauri::command]
async fn style_profile(
    root: State<'_, Root>,
    domain: String,
    scope: String,
) -> Reply<oyd_library::style::StyleProfile> {
    work(root.0.clone(), move |lib| {
        lib.style_profile(&domain, &scope, false)
    })
    .await
}

#[tauri::command]
async fn add_preference(
    root: State<'_, Root>,
    domain: String,
    scope: String,
    polarity: String,
    statement: String,
    share: bool,
) -> Reply<String> {
    work(root.0.clone(), move |mut lib| {
        lib.add_preference(&domain, &scope, &polarity, &statement, None, share)
    })
    .await
}

#[tauri::command]
async fn list_preferences(
    root: State<'_, Root>,
    domain: String,
    scope: String,
) -> Reply<Vec<oyd_library::style::PreferenceRecord>> {
    work(root.0.clone(), move |lib| lib.preferences(&domain, &scope)).await
}

#[tauri::command]
async fn update_preference(
    root: State<'_, Root>,
    id: String,
    domain: String,
    scope: String,
    polarity: String,
    statement: String,
    share: bool,
) -> Reply<()> {
    work(root.0.clone(), move |mut lib| {
        lib.update_preference(&id, &domain, &scope, &polarity, &statement, share)
    })
    .await
}

#[tauri::command]
async fn remove_preference(root: State<'_, Root>, id: String) -> Reply<()> {
    work(root.0.clone(), move |mut lib| lib.remove_preference(&id)).await
}

#[tauri::command]
async fn set_style_shared(root: State<'_, Root>, enabled: bool) -> Reply<()> {
    work(root.0.clone(), move |mut lib| lib.set_style_shared(enabled)).await
}

#[tauri::command]
async fn record_feedback(root: State<'_, Root>, id: String, kind: String) -> Reply<String> {
    work(root.0.clone(), move |mut lib| {
        lib.record_feedback(&id, &kind)
    })
    .await
}

fn codex_config_path() -> Result<std::path::PathBuf, String> {
    let home = std::env::var_os("HOME").ok_or("Home directory unavailable")?;
    Ok(std::path::PathBuf::from(home).join(".codex/config.toml"))
}

#[derive(serde::Serialize)]
struct AgentPreview {
    status: String,
    detail: String,
    path: String,
    collision: bool,
    other_servers: Vec<String>,
    block: String,
    installed: bool,
    server_ready: bool,
    server_path: String,
    repair: String,
    host_status: String,
    host_detail: String,
    claude: String,
    copilot: String,
    app_library: String,
    codex_library: String,
    host_library: String,
    library_kind: String,
    mismatch: bool,
    activity: String,
    analysis_enabled: bool,
    style_enabled: bool,
}

fn connection_verified(library: &std::path::Path) -> bool {
    let Ok(text) = std::fs::read_to_string(library.join("mcp-access.log")) else {
        return false;
    };
    text.lines().any(|line| {
        let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
            return false;
        };
        let tool = value
            .get("tool")
            .and_then(|item| item.as_str())
            .unwrap_or("");
        let client = value
            .get("client")
            .and_then(|item| item.as_str())
            .unwrap_or("");
        tool == "search_designs"
            && !client.is_empty()
            && client != "unknown"
            && client != "oyd-verification"
    })
}

fn host_registration() -> (String, String, String) {
    let Ok(home) = std::env::var("HOME") else {
        return (
            "Error".into(),
            "Home directory unavailable".into(),
            String::new(),
        );
    };
    let path = std::path::PathBuf::from(home).join(
        "Library/Application Support/Google/Chrome/NativeMessagingHosts/app.openyourdesign.host.json",
    );
    let Ok(text) = std::fs::read_to_string(&path) else {
        return (
            "Not configured".into(),
            "Chrome does not have the OpenYourDesign host manifest.".into(),
            String::new(),
        );
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return (
            "Error".into(),
            "The Chrome host manifest could not be parsed.".into(),
            String::new(),
        );
    };
    let host = value
        .get("path")
        .and_then(|item| item.as_str())
        .unwrap_or("");
    if host.is_empty() || !std::path::Path::new(host).is_file() {
        return (
            "Error".into(),
            "The registered host path does not exist. Reinstall the host from this app.".into(),
            String::new(),
        );
    }
    let host_library = host_library_from(host);
    (
        "Configured".into(),
        format!("Host manifest: {}", path.display()),
        host_library,
    )
}

fn host_library_from(path: &str) -> String {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    if let Some(value) = text.split("OYD_LIBRARY=").nth(1) {
        let value = value
            .trim()
            .trim_matches(['"', '\''])
            .split(['\n', ';'])
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches(['"', '\'']);
        let value = value.strip_prefix("$HOME").map_or_else(
            || value.to_owned(),
            |rest| {
                let home = std::env::var("HOME").unwrap_or_default();
                format!("{home}{rest}")
            },
        );
        if value.starts_with('/') {
            return value;
        }
    }
    oyd_library::default_root()
        .map(|path| path.display().to_string())
        .unwrap_or_default()
}

#[tauri::command]
async fn agent_preview(root: State<'_, Root>) -> Reply<AgentPreview> {
    let path = codex_config_path()?;
    let installed = oyd_library::providers::find_executable("codex").is_some();
    let server = oyd_library::providers::app_tool("oyd-mcp");
    let server_ready = server.is_some();
    let server_path = server
        .as_ref()
        .map(|path| path.canonicalize().unwrap_or_else(|_| path.clone()))
        .map(|path| path.display().to_string())
        .unwrap_or_default();
    let library = root.0.canonicalize().map_err(|error| error.to_string())?;
    let library = library.to_str().ok_or("Invalid library path")?.to_owned();
    let existing_text = std::fs::read_to_string(&path).unwrap_or_default();
    let analysis_on = existing_text.contains("--analysis");
    let style_on = existing_text.contains("--style");
    let mut args = vec!["--library".to_owned(), library.clone()];
    if analysis_on {
        args.push("--analysis".into());
    }
    if style_on {
        args.push("--style".into());
    }
    let block = if server_ready {
        format!(
            "[mcp_servers.openyourdesign]\ncommand = {}\nargs = {}\n",
            serde_json::to_string(&server_path).map_err(|error| error.to_string())?,
            serde_json::to_string(&args).map_err(|error| error.to_string())?
        )
    } else {
        String::new()
    };
    let existing = existing_text;
    let plan = if block.is_empty() {
        oyd_library::connect::plan_codex_config(
            &existing,
            "[mcp_servers.openyourdesign]\ncommand = \"oyd-mcp\"\n",
        )
        .map_err(|error| error.to_string())?
    } else {
        oyd_library::connect::plan_codex_config(&existing, &block)
            .map_err(|error| error.to_string())?
    };
    let configured = oyd_library::connect::codex_configured(&path);
    let registered = oyd_library::connect::configured_command(&existing);
    let registered_missing = registered
        .as_ref()
        .is_some_and(|command| !std::path::Path::new(command).is_file());
    let moved = server_ready
        && registered
            .as_ref()
            .is_some_and(|command| command != &server_path);
    let backup = path.with_extension("toml.oyd-backup");
    let disconnected = !configured
        && std::fs::read_to_string(&backup)
            .map(|text| text.contains("[mcp_servers.openyourdesign]"))
            .unwrap_or(false);
    let (host_status, host_detail, host_library) = host_registration();
    let app_library = library.clone();
    let codex_library = oyd_library::connect::configured_library(&existing).unwrap_or_default();
    let mismatch = !codex_library.is_empty() && codex_library != app_library
        || !host_library.is_empty() && host_library != app_library;
    let activity_record = std::fs::read_to_string(root.0.join("mcp-access.log"))
        .ok()
        .and_then(|text| oyd_library::connect::latest_agent_activity(&text));
    let activity = activity_record
        .as_ref()
        .map(|item| {
            if item.recorded_name {
                format!(
                    "{} called {} at {}. Scope: {}.",
                    item.client, item.tool, item.at, item.scope
                )
            } else {
                format!(
                    "A session called {} at {}. The client name was not recorded. Scope: {}.",
                    item.tool, item.at, item.scope
                )
            }
        })
        .unwrap_or_default();
    let (status, detail, repair) = if !installed {
        (
            "Not installed",
            "Codex CLI was not found in the usual install locations.",
            "",
        )
    } else if !server_ready {
        (
            "Error",
            "This app bundle does not contain oyd-mcp. Register stays off until the bundled server is present.",
            "",
        )
    } else if registered_missing {
        (
            "Error",
            "Codex points at an OpenYourDesign server that is no longer on disk.",
            "Approve an update to point Codex at this app.",
        )
    } else if moved || mismatch {
        (
            "Configuration mismatch",
            "The app, Codex, and the browser host do not all use the same library.",
            "Approve an update to point Codex at this app.",
        )
    } else if configured && activity_record.is_some() {
        (
            "Agent activity observed",
            "A client called this server. A protocol test does not count. A missing client name does not mean the call failed.",
            "",
        )
    } else if configured && server_ready {
        (
            "Reachable",
            "Codex points at the oyd-mcp in this app. No agent call is recorded yet.",
            "",
        )
    } else if configured && connection_verified(&root.0) {
        (
            "Connection verified",
            "A Codex session called search_designs on this library. A protocol test alone does not set this state.",
            "",
        )
    } else if configured {
        (
            "Configured",
            "The Codex file contains this server. A protocol test does not count as a Codex session.",
            "",
        )
    } else if disconnected {
        (
            "Disconnected",
            "The OpenYourDesign entry was removed. Other servers were left in place.",
            "",
        )
    } else {
        (
            "Not configured",
            "Codex is installed. This server is not in the Codex file yet.",
            "",
        )
    };
    Ok(AgentPreview {
        status: status.into(),
        detail: detail.into(),
        path: path.display().to_string(),
        collision: plan.collision,
        other_servers: plan.other_servers,
        block,
        installed,
        server_ready,
        server_path,
        repair: repair.into(),
        host_status,
        host_detail,
        claude: if oyd_library::providers::find_executable("claude").is_some() {
            "CLI found. No session has been verified.".into()
        } else {
            "Not installed".into()
        },
        copilot: if oyd_library::providers::find_executable("copilot").is_some() {
            "CLI found. No session has been verified.".into()
        } else {
            "Not installed".into()
        },
        app_library,
        codex_library,
        host_library,
        library_kind: oyd_library::connect::library_kind(std::path::Path::new(&library)),
        mismatch,
        activity,
        analysis_enabled: analysis_on,
        style_enabled: existing.contains("--style"),
    })
}

#[tauri::command]
async fn agent_install(
    root: State<'_, Root>,
    approved: bool,
    allow_analysis: Option<bool>,
    allow_style: Option<bool>,
) -> Reply<bool> {
    if !approved {
        return Err(
            "Approve the Codex config change before registration. Nothing was written.".into(),
        );
    }
    let server = oyd_library::providers::app_tool("oyd-mcp")
        .ok_or("oyd-mcp is not in this app bundle. Nothing was written.")?;
    let server = server.canonicalize().unwrap_or(server);
    let path = codex_config_path()?;
    let library = root.0.canonicalize().map_err(|error| error.to_string())?;
    let library = library.to_str().ok_or("Invalid library path")?.to_owned();
    let existing = std::fs::read_to_string(&path).unwrap_or_default();
    let analysis = allow_analysis.unwrap_or_else(|| existing.contains("--analysis"));
    let style = allow_style.unwrap_or_else(|| existing.contains("--style"));
    let mut args = vec!["--library".to_owned(), library];
    if analysis {
        args.push("--analysis".into());
    }
    if style {
        args.push("--style".into());
    }
    let block = format!(
        "[mcp_servers.openyourdesign]\ncommand = {}\nargs = {}\n",
        serde_json::to_string(&server.display().to_string()).map_err(|error| error.to_string())?,
        serde_json::to_string(&args).map_err(|error| error.to_string())?
    );
    oyd_library::connect::install_codex_config(&path, &block).map_err(|error| error.to_string())?;
    Ok(true)
}

#[tauri::command]
async fn agent_remove(approved: bool) -> Reply<bool> {
    if !approved {
        return Err(
            "Approve removal before the Codex config is changed. Nothing was written.".into(),
        );
    }
    oyd_library::connect::remove_codex_server(&codex_config_path()?)
        .map_err(|error| error.to_string())?;
    Ok(true)
}

#[tauri::command]
async fn import_analysis(
    root: State<'_, Root>,
    id: String,
    document: String,
    model: String,
    duration: String,
    usage: String,
) -> Reply<Asset> {
    work(root.0.clone(), move |mut lib| {
        oyd_library::intelligence::import_model_json(
            &mut lib,
            &id,
            &document,
            oyd_library::intelligence::ImportedRun {
                model: &model,
                duration: &duration,
                usage: &usage,
            },
        )
    })
    .await
}

#[tauri::command]
async fn backup(app: AppHandle, root: State<'_, Root>) -> Reply<bool> {
    let (send, recv) = tokio::sync::oneshot::channel();
    app.dialog()
        .file()
        .set_file_name("OpenYourDesign Backup")
        .save_file(move |path| {
            let _ = send.send(path);
        });
    let Some(path) = recv.await.map_err(|_| "Backup dialog interrupted")? else {
        return Ok(false);
    };
    let path = path
        .into_path()
        .map_err(|_| "Choose a local backup destination")?;
    work(root.0.clone(), move |lib| {
        oyd_library::portable::backup(&lib, &path)
    })
    .await?;
    Ok(true)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let root = match std::env::var_os("OYD_LIBRARY") {
                Some(path) => {
                    let path = PathBuf::from(path);
                    if !path.is_absolute() {
                        return Err("OYD_LIBRARY must be an absolute path".into());
                    }
                    path
                }
                None => app.path().app_data_dir()?,
            };
            app.manage(Root(root));
            Ok(())
        })
        .on_webview_event(|view, event| {
            let tauri::WebviewEvent::DragDrop(event) = event else {
                return;
            };
            match event {
                tauri::DragDropEvent::Enter { .. } => {
                    let _ = view.emit("oyd-drag", true);
                }
                tauri::DragDropEvent::Leave => {
                    let _ = view.emit("oyd-drag", false);
                }
                tauri::DragDropEvent::Drop { paths, .. } => {
                    let _ = view.emit("oyd-drag", false);
                    let view = view.clone();
                    let paths = paths.clone();
                    let root = view.state::<Root>().0.clone();
                    tauri::async_runtime::spawn(async move {
                        let result = work(root, move |mut lib| {
                            let mut results = Vec::new();
                            for path in paths.into_iter().take(100) {
                                results.push(lib.import_path(&path).map_err(|e| e.to_string()));
                            }
                            Ok(results)
                        })
                        .await;
                        let _ = view.emit("oyd-import", &result);
                    });
                }
                _ => {}
            }
        })
        .invoke_handler(tauri::generate_handler![
            list,
            collections,
            add_collection,
            rename_collection,
            delete_collection,
            empty_trash,
            import_pack,
            thumb,
            import_encoded,
            pick_images,
            update,
            save_link,
            capture_page,
            open_website,
            revise,
            history,
            export,
            library_path,
            providers,
            provider_models,
            provider_login,
            open_auth_url,
            provider_plan,
            store_key,
            remove_key,
            set_default_provider,
            measure,
            analyze_live,
            jobs,
            restore_revision,
            purge,
            render_text,
            design_kits,
            create_kit,
            recompose_kit,
            delete_kit,
            export_kit,
            mcp_snippet,
            analysis_bundle,
            import_analysis,
            reveal_folder,
            import_bundle_result,
            shares,
            set_share,
            save_contract,
            prepare_analysis,
            authorize_analysis,
            cancel_analysis,
            reject_analysis,
            accept_analysis,
            analysis_tasks,
            analysis_review,
            agent_preview,
            agent_install,
            agent_remove,
            backup,
            demo,
            style_profile,
            add_preference,
            update_preference,
            list_preferences,
            remove_preference,
            set_style_shared,
            record_feedback
        ])
        .run(tauri::generate_context!())
        .expect("Unable to start OpenYourDesign");
}

#[tauri::command]
async fn demo(root: State<'_, Root>) -> Reply<usize> {
    work(root.0.clone(), move |mut lib| {
        let collection = lib
            .collections()?
            .into_iter()
            .find(|c| c.name == "Studio references")
            .map(Ok)
            .unwrap_or_else(|| lib.create_collection("Studio references"))?;
        let mut count = 0;
        for (title, kind, bytes, tags, summary, prompt) in DEMO {
            let existing = lib
                .list(title, "all", 100)?
                .into_iter()
                .any(|a| a.title == *title && a.collection.as_deref() == Some(&collection.id));
            if existing {
                continue;
            }
            let a =
                lib.import_visual(title, bytes, kind, "", &serde_json::json!({"fixture":true}))?;
            lib.update(
                &a.id,
                Changes {
                    tags: Some(tags.to_string()),
                    collection: Some(collection.id.clone()),
                    ..Changes::default()
                },
            )?;
            lib.revise(&a.id, summary, prompt, "fixture")?;
            count += 1;
        }
        Ok(count)
    })
    .await
}
type DemoReference = (
    &'static str,
    &'static str,
    &'static [u8],
    &'static str,
    &'static str,
    &'static str,
);

const DEMO: &[DemoReference] = &[
    ("Botanical Fieldnotes","web",include_bytes!("../../fixtures/botanical.png"),"editorial, serif, nature","An editorial field guide with generous margins, warm paper tones, and olive accents.","Design an editorial guide for a new subject. Use a large serif title, a compact metadata line, an organic photograph crop, and ample breathing room. Retain strong text contrast."),
    ("Still Life in Ochre","image",include_bytes!("../../fixtures/ochre.png"),"still life, warm, abstract","An abstract still life with warm ochre planes and soft overlapping forms.","Compose an abstract still life for a new subject. Use layered ochre, sand, and rust shapes, angled afternoon light, and negative space. Keep edges soft and preserve a quiet composition."),
    ("Forma Objects","web",include_bytes!("../../fixtures/forma.png"),"commerce, minimal, gallery","A pared-back product page that pairs a large sculptural object with restrained sans-serif typography.","Build a minimal product page around a new object. Use a single dominant visual, a short feature statement, compact metadata, and a clear primary action."),
    ("After Hours","web",include_bytes!("../../fixtures/after.png"),"dashboard, dark, data","A high-contrast metrics dashboard with a charcoal surface and sparing green highlights.","Design a dark metrics dashboard for a different domain. Keep labels compact and legible, reserve green for emphasis, and provide text equivalents for data trends."),
    ("Sienna Archive","image",include_bytes!("../../fixtures/sienna.png"),"texture, warm, architecture","A graphic interpretation of architectural arches with a muted rose and clay palette.","Create a quiet architectural study with repeated arch forms, a muted clay palette, and subtle grain. Change the subject while preserving the rhythm and lighting."),
    ("Soft Geometry","image",include_bytes!("../../fixtures/geometry.png"),"abstract, blue, composition","A sculptural composition in muted blue with asymmetry and large areas of negative space.","Compose a new abstract image using asymmetrical blue forms, a soft neutral backdrop, and strong silhouette contrast. Keep the layout spare and tactile."),
];
