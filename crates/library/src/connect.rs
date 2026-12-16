use crate::{policy, providers, Library};
use anyhow::{bail, Context, Result};
use serde_json::{json, Value};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn contract_lines(analysis: &Value) -> String {
    let rules = analysis
        .get("contract")
        .and_then(|contract| contract.get("rules"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut locked = Vec::new();
    let mut flexible = Vec::new();
    let mut negative = Vec::new();
    let mut unknown = Vec::new();
    for rule in rules {
        let text = rule
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("");
        let value = rule.get("value").and_then(Value::as_str).unwrap_or("");
        let line = if value.is_empty() {
            format!("- {text}")
        } else {
            format!("- {text} Value: {value}.")
        };
        match rule.get("category").and_then(Value::as_str).unwrap_or("") {
            "locked" => locked.push(line),
            "flexible" => flexible.push(line),
            "negative" => negative.push(line),
            "unknown" => unknown.push(line),
            _ => {}
        }
    }
    let section = |items: Vec<String>| {
        if items.is_empty() {
            "None set by the user.".to_owned()
        } else {
            items.join("\n")
        }
    };
    format!(
        "Design contract\nLocked\n{}\n\nFlexible\n{}\n\nDo not\n- Do not add decorative illustrations, icons, or an extra visual system unless a locked or flexible rule requests them.\n{}\n\nUnknown\n{}",
        section(locked),
        section(flexible),
        section(negative),
        section(unknown)
    )
}

pub fn analysis_command(directory: &Path) -> String {
    format!(
        "codex exec --ignore-user-config --ignore-rules --ephemeral --skip-git-repo-check --sandbox read-only --color never -C {} -i reference.png --output-schema schema.json -o result.json \"Follow instruction.txt and measured.json. Return only the JSON object. Do not read or modify files outside this folder.\"",
        directory.display()
    )
}

#[derive(Debug)]
pub struct ConfigPlan {
    pub collision: bool,
    pub other_servers: Vec<String>,
    pub next: String,
}

pub fn plan_codex_config(existing: &str, block: &str) -> Result<ConfigPlan> {
    let mut other_servers = Vec::new();
    let mut collision = false;
    let mut kept = String::new();
    let mut skipping = false;
    for line in existing.lines() {
        if let Some(name) = server_name(line) {
            skipping = name == "openyourdesign";
            collision |= skipping;
            if !skipping {
                other_servers.push(name);
                kept.push_str(line);
                kept.push('\n');
            }
            continue;
        }
        if skipping {
            if line.starts_with('[') {
                skipping = false;
                kept.push_str(line);
                kept.push('\n');
            }
            continue;
        }
        kept.push_str(line);
        kept.push('\n');
    }
    if !kept.is_empty() && !kept.ends_with('\n') {
        kept.push('\n');
    }
    if !kept.is_empty() && !kept.ends_with("\n\n") {
        kept.push('\n');
    }
    kept.push_str(block.trim());
    kept.push('\n');
    if kept.matches("[mcp_servers.openyourdesign]").count() != 1 {
        bail!("Codex config preview was not valid");
    }
    for name in &other_servers {
        let header = format!("[mcp_servers.{name}]");
        if !kept.contains(&header) {
            bail!("Codex config preview dropped an existing server");
        }
    }
    Ok(ConfigPlan {
        collision,
        other_servers,
        next: kept,
    })
}

fn server_name(line: &str) -> Option<String> {
    let line = line.trim();
    let rest = line.strip_prefix("[mcp_servers.")?.strip_suffix(']')?;
    if rest.is_empty()
        || !rest
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        return None;
    }
    Some(rest.to_owned())
}

pub fn install_codex_config(path: &Path, block: &str) -> Result<Option<PathBuf>> {
    let parent = path.parent().context("Config path is incomplete")?;
    if !parent.is_dir() {
        bail!("The agent config folder does not exist yet");
    }
    let existing = if path.is_file() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };
    if let Some(command) = configured_command(&existing) {
        if std::path::Path::new(&command)
            .file_name()
            .and_then(|name| name.to_str())
            != Some("oyd-mcp")
        {
            bail!("An OpenYourDesign entry already exists and does not point at oyd-mcp. Nothing was written.");
        }
    }
    let plan = plan_codex_config(&existing, block)?;
    let backup = if path.is_file() {
        let backup = backup_path(path);
        fs::copy(path, &backup)?;
        Some(backup)
    } else {
        None
    };
    replace_file(path, plan.next.as_bytes())?;
    let written = fs::read_to_string(path)?;
    let valid = written.contains("[mcp_servers.openyourdesign]")
        && plan
            .other_servers
            .iter()
            .all(|name| written.contains(&format!("[mcp_servers.{name}]")));
    if !valid {
        if let Some(backup) = &backup {
            let _ = fs::copy(backup, path);
        }
        bail!("The written Codex config failed validation and was restored");
    }
    Ok(backup)
}

pub fn backup_path(path: &Path) -> PathBuf {
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("config.toml");
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let primary = parent.join(format!("{file_name}.oyd-backup"));
    if !primary.exists() {
        return primary;
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut candidate = parent.join(format!("{file_name}.oyd-backup-{secs}"));
    let mut extra = 1u32;
    while candidate.exists() {
        candidate = parent.join(format!("{file_name}.oyd-backup-{secs}-{extra}"));
        extra += 1;
    }
    candidate
}

fn replace_file(path: &Path, bytes: &[u8]) -> Result<()> {
    let temporary = path.with_extension("toml.oyd-tmp");
    fs::write(&temporary, bytes)?;
    fs::rename(&temporary, path)?;
    Ok(())
}

pub fn remove_codex_server(path: &Path) -> Result<Option<PathBuf>> {
    if !path.is_file() {
        return Ok(None);
    }
    let existing = fs::read_to_string(path)?;
    let plan = plan_codex_config(
        &existing,
        "[mcp_servers.openyourdesign]\ncommand = \"remove\"\n",
    )?;
    let next = plan
        .next
        .split("[mcp_servers.openyourdesign]")
        .next()
        .unwrap_or("")
        .to_owned();
    let backup = backup_path(path);
    fs::copy(path, &backup)?;
    if next.trim().is_empty() {
        fs::remove_file(path)?;
    } else {
        replace_file(path, next.as_bytes())?;
    }
    Ok(Some(backup))
}

pub fn codex_configured(path: &Path) -> bool {
    fs::read_to_string(path)
        .map(|text| text.contains("[mcp_servers.openyourdesign]"))
        .unwrap_or(false)
}

pub fn configured_library(text: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines() {
        if let Some(name) = server_name(line) {
            if inside {
                break;
            }
            inside = name == "openyourdesign";
            continue;
        }
        if !inside {
            continue;
        }
        let trimmed = line.trim();
        let Some(value) = trimmed.strip_prefix("args") else {
            continue;
        };
        let value = value.trim().strip_prefix('=')?.trim();
        let Ok(args) = serde_json::from_str::<Vec<String>>(value) else {
            continue;
        };
        let mut items = args.iter();
        while let Some(item) = items.next() {
            if item == "--library" {
                return items.next().cloned();
            }
        }
    }
    None
}

#[derive(Clone, Debug)]
pub struct AgentActivity {
    pub tool: String,
    pub client: String,
    pub at: String,
    pub scope: String,
    pub recorded_name: bool,
}

pub fn latest_agent_activity(text: &str) -> Option<AgentActivity> {
    let mut found = None;
    for line in text.lines() {
        let Ok(value) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        let tool = value.get("tool").and_then(Value::as_str).unwrap_or("");
        let client = value.get("client").and_then(Value::as_str).unwrap_or("");
        if tool.is_empty() || client == "oyd-verification" {
            continue;
        }
        if !matches!(
            tool,
            "search_designs"
                | "get"
                | "list_pending_analyses"
                | "get_analysis_input"
                | "submit_analysis_result"
        ) {
            continue;
        }
        if value.get("ok").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        found = Some(AgentActivity {
            tool: tool.to_owned(),
            client: client.to_owned(),
            at: value
                .get("at")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned(),
            scope: value
                .get("scope")
                .and_then(Value::as_str)
                .unwrap_or("shared")
                .to_owned(),
            recorded_name: !client.is_empty() && client != "unknown",
        });
    }
    found
}

pub fn library_kind(path: &Path) -> String {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("");
    if name == "OpenYourDesign-Test" {
        "Test library".to_owned()
    } else if crate::default_root().ok().as_deref() == Some(path) {
        "Personal library".to_owned()
    } else {
        "Custom library".to_owned()
    }
}

pub fn configured_command(text: &str) -> Option<String> {
    let mut inside = false;
    for line in text.lines() {
        if let Some(name) = server_name(line) {
            if inside {
                break;
            }
            inside = name == "openyourdesign";
            continue;
        }
        if !inside {
            continue;
        }
        let trimmed = line.trim();
        let Some(value) = trimmed.strip_prefix("command") else {
            continue;
        };
        let value = value.trim().strip_prefix('=')?.trim();
        if let Ok(parsed) = serde_json::from_str::<String>(value) {
            return Some(parsed);
        }
        return Some(value.trim_matches('"').to_owned());
    }
    None
}

pub fn browser_page_url(value: &str) -> Result<String> {
    let url = policy::capture_url(value).or_else(|_| {
        let parsed = url::Url::parse(value.trim())
            .map_err(|_| anyhow::anyhow!("Enter the page URL from the browser tab"))?;
        if !matches!(parsed.scheme(), "http" | "https")
            || parsed.host_str().is_none()
            || !parsed.username().is_empty()
            || parsed.password().is_some()
        {
            bail!("That tab cannot be saved");
        }
        let host = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
        if host.is_empty()
            || host.ends_with(".local")
            || matches!(
                parsed.scheme(),
                "chrome" | "chrome-extension" | "edge" | "about" | "devtools" | "view-source"
            )
        {
            bail!("That tab cannot be saved");
        }
        Ok(parsed)
    })?;
    let text = url.to_string();
    let lower = text.to_ascii_lowercase();
    if lower.starts_with("chrome:")
        || lower.starts_with("chrome-extension:")
        || lower.starts_with("edge:")
        || lower.starts_with("about:")
        || lower.starts_with("devtools:")
        || lower.starts_with("view-source:")
    {
        bail!("That tab cannot be saved");
    }
    Ok(text)
}

pub struct SavedCapture {
    pub asset: crate::Asset,
    pub duplicate: bool,
}

pub fn import_browser_message(library: &mut Library, message: &Value) -> Result<crate::Asset> {
    Ok(save_browser_capture(library, message)?.asset)
}

pub fn save_browser_capture(library: &mut Library, message: &Value) -> Result<SavedCapture> {
    let object = message
        .as_object()
        .context("Capture message must be an object")?;
    for key in object.keys() {
        if forbidden_key(key) {
            bail!("The capture included a field OpenYourDesign does not accept");
        }
    }
    if object.get("version").and_then(Value::as_u64) != Some(1) {
        bail!("Unsupported capture message");
    }
    let url = browser_page_url(object.get("url").and_then(Value::as_str).unwrap_or(""))?;
    let title = object
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("Browser capture")
        .trim();
    let title = if title.is_empty() {
        "Browser capture"
    } else {
        title
    };
    let png = object
        .get("png_base64")
        .and_then(Value::as_str)
        .context("Capture image is missing")?;
    let bytes = providers::base64_decode(png).context("Capture image could not be read")?;
    if bytes.len() > 8 * 1024 * 1024 {
        bail!("Capture image exceeds the 8 MiB limit");
    }
    let viewport = object.get("viewport").cloned().unwrap_or(json!({}));
    let measurements = sanitize_measurements(object.get("measurements"))?;
    let evidence = json!({
        "capture": "browser",
        "rendered_by": "user-browser",
        "url": url,
        "title": title,
        "viewport": viewport,
        "captured_at": object.get("captured_at").and_then(Value::as_str).unwrap_or(""),
        "measurements": measurements,
    });
    if let Some(existing) = library.existing_capture(&crate::sha(&bytes), &url)? {
        return Ok(SavedCapture {
            asset: existing,
            duplicate: true,
        });
    }
    let mut asset = library.import_visual(title, &bytes, "image", &url, &evidence)?;
    if let Some(collection) = object.get("collection").and_then(Value::as_str) {
        if !collection.is_empty() {
            asset = library.update(
                &asset.id,
                crate::Changes {
                    collection: Some(collection.to_owned()),
                    ..crate::Changes::default()
                },
            )?;
        }
    }
    Ok(SavedCapture {
        asset,
        duplicate: false,
    })
}

fn forbidden_key(key: &str) -> bool {
    let key = key.to_ascii_lowercase();
    matches!(
        key.as_str(),
        "cookie"
            | "cookies"
            | "html"
            | "localstorage"
            | "sessionstorage"
            | "token"
            | "password"
            | "authorization"
            | "set-cookie"
    )
}

fn sanitize_measurements(value: Option<&Value>) -> Result<Value> {
    let Some(items) = value.and_then(Value::as_array) else {
        return Ok(json!([]));
    };
    if items.len() > 16 {
        bail!("Too many style measurements");
    }
    let allowed = [
        "element",
        "color",
        "backgroundColor",
        "fontFamily",
        "fontSize",
        "fontWeight",
        "lineHeight",
        "padding",
        "margin",
        "gap",
        "borderRadius",
    ];
    let mut clean = Vec::new();
    for item in items {
        let Some(object) = item.as_object() else {
            continue;
        };
        let mut kept = serde_json::Map::new();
        for (key, value) in object {
            if forbidden_key(key) {
                bail!("The capture included a field OpenYourDesign does not accept");
            }
            if allowed.contains(&key.as_str()) {
                if let Some(text) = value.as_str() {
                    kept.insert(key.clone(), Value::String(text.chars().take(180).collect()));
                }
            }
        }
        clean.push(Value::Object(kept));
    }
    Ok(Value::Array(clean))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_keeps_other_servers_and_can_be_removed() -> Result<()> {
        let existing = "[mcp_servers.notes]\ncommand = \"notes\"\n\n[mcp_servers.alpha]\ncommand = \"alpha\"\n";
        let block = "[mcp_servers.openyourdesign]\ncommand = \"oyd-mcp\"\nargs = []\n";
        let plan = plan_codex_config(existing, block)?;
        assert!(!plan.collision);
        assert_eq!(plan.other_servers, vec!["notes".to_owned(), "alpha".into()]);
        assert!(plan.next.contains("[mcp_servers.notes]"));
        assert!(plan.next.contains("[mcp_servers.alpha]"));
        assert_eq!(plan.next.matches("[mcp_servers.openyourdesign]").count(), 1);
        let again = plan_codex_config(&plan.next, block)?;
        assert!(again.collision);
        assert_eq!(
            again.next.matches("[mcp_servers.openyourdesign]").count(),
            1
        );
        assert!(again.next.contains("command = \"notes\""));
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        fs::write(&path, existing)?;
        install_codex_config(&path, block)?;
        install_codex_config(&path, block)?;
        let names = fs::read_dir(dir.path())?
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        assert!(names.iter().any(|name| name == "config.toml.oyd-backup"));
        assert!(names
            .iter()
            .any(|name| name.starts_with("config.toml.oyd-backup-")));
        assert!(!names.iter().any(|name| name.contains(".toml.toml")));
        let removed = remove_codex_server(&path)?;
        assert!(removed.unwrap().is_file());
        let text = fs::read_to_string(&path)?;
        assert!(!text.contains("openyourdesign"));
        assert!(text.contains("[mcp_servers.notes]"));
        install_codex_config(&path, block)?;
        let restored = fs::read_to_string(&path)?;
        assert!(restored.contains("[mcp_servers.openyourdesign]"));
        assert!(restored.contains("[mcp_servers.notes]"));
        assert!(restored.contains("[mcp_servers.alpha]"));
        Ok(())
    }

    #[test]
    fn foreign_openyourdesign_entry_is_not_replaced() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let path = dir.path().join("config.toml");
        fs::write(
            &path,
            "[mcp_servers.openyourdesign]\ncommand = \"/usr/bin/other\"\n",
        )?;
        let error = install_codex_config(
            &path,
            "[mcp_servers.openyourdesign]\ncommand = \"/Applications/oyd-mcp\"\n",
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("does not point"));
        assert!(fs::read_to_string(&path)?.contains("/usr/bin/other"));
        Ok(())
    }

    #[test]
    fn browser_capture_rejects_internal_pages_and_secrets() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let png = providers::base64_encode(include_bytes!("../../../fixtures/forma.png"));
        let saved = import_browser_message(
            &mut library,
            &json!({
                "version": 1,
                "url": "https://example.com/journal",
                "title": "Example",
                "png_base64": png,
                "viewport": {"width": 1280, "height": 800},
                "measurements": [{"element":"h1","fontSize":"56px","color":"#111"}]
            }),
        )?;
        assert_eq!(saved.evidence["capture"], "browser");
        assert_eq!(saved.kind, "image");
        assert!(saved.revision.is_none());
        assert!(import_browser_message(
            &mut library,
            &json!({"version":1,"url":"chrome://settings","title":"x","png_base64":"aa"})
        )
        .is_err());
        assert!(import_browser_message(
            &mut library,
            &json!({"version":1,"url":"https://example.com","title":"x","png_base64":"aa","cookies":"secret"})
        )
        .is_err());
        Ok(())
    }

    #[test]
    fn contract_is_included_in_the_existing_export() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let asset = library.import_visual(
            "Forma",
            include_bytes!("../../../fixtures/forma.png"),
            "image",
            "",
            &json!({}),
        )?;
        let saved = crate::intelligence::save_contract(
            &mut library,
            &asset.id,
            &[json!({
                "id": "palette",
                "category": "locked",
                "description": "Keep the measured palette",
                "value": "#E7E5DC"
            })],
        )?;
        let text = crate::render(&saved, "design-md")?;
        assert!(text.contains("Keep the measured palette"));
        assert!(text.contains("Revision origin:"));
        assert!(saved
            .prompt
            .as_deref()
            .unwrap_or("")
            .contains("Do not add decorative illustrations"));
        Ok(())
    }
}
