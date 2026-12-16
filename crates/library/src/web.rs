use crate::{egress::Proxy, policy, read_image, runtime, Library};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use serde_json::Value;
use std::{
    fs,
    io::Read,
    net::TcpListener,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc,
    },
    thread,
    time::Duration,
};

/// A model-facing, read-only browser session for one public website.
/// The model can inspect, scroll, open same-origin links, and click safe buttons.
/// It never receives a shell, file, form-submission, or cross-origin navigation tool.
pub struct AgentBrowser {
    node: PathBuf,
    worker: PathBuf,
    target: url::Url,
    current_url: url::Url,
    proxy: Proxy,
    calls: usize,
    history: Vec<(String, String)>,
}

impl AgentBrowser {
    pub fn start(node: &Path, worker: &Path, source: &str, cancel: &AtomicBool) -> Result<Self> {
        let target = policy::capture_url(source)?;
        egress_check(node, worker, cancel)?;
        Ok(Self {
            node: node.to_owned(),
            worker: worker.to_owned(),
            current_url: target.clone(),
            target,
            proxy: Proxy::start()?,
            calls: 0,
            history: Vec::new(),
        })
    }

    pub fn call(&mut self, arguments: &Value, cancel: &AtomicBool) -> Result<Value> {
        if self.calls >= 5 {
            bail!("The website browsing limit of five actions was reached");
        }
        self.calls += 1;
        let action = arguments
            .get("action")
            .and_then(Value::as_str)
            .unwrap_or("inspect");
        let value = match action {
            "inspect" => String::new(),
            "scroll" => {
                let position = arguments
                    .get("scroll_y")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                position.min(8_000).to_string()
            }
            "open_link" => {
                let raw = arguments.get("url").and_then(Value::as_str).unwrap_or("");
                if raw.len() > 2_048 {
                    bail!("The link is too long");
                }
                let link = same_site_link(&self.target, &self.current_url, raw)?;
                link.to_string()
            }
            "click_button" => {
                let label = arguments.get("label").and_then(Value::as_str).unwrap_or("");
                if label.trim().is_empty()
                    || label.chars().count() > 80
                    || label.chars().any(char::is_control)
                {
                    bail!("Choose a visible button by its short label");
                }
                label.trim().to_owned()
            }
            _ => bail!("Choose inspect, scroll, open_link, or click_button"),
        };
        let stage = tempfile::tempdir()?;
        let proxy_url = self.proxy.url();
        let history = serde_json::to_string(&self.history)?;
        let args = [
            self.worker.to_str().context("Invalid browser worker")?,
            "agent",
            &proxy_url,
            self.target.as_str(),
            action,
            &value,
            &history,
            stage.path().to_str().context("Invalid browser stage")?,
        ];
        let env: Vec<_> = std::env::vars().collect();
        let (status, _, stderr) = runtime::run_command(
            &self.node,
            &args,
            stage.path(),
            &env,
            Duration::from_secs(22),
            cancel,
        )?;
        if !status.success() {
            bail!(
                "Website inspection failed. {}",
                String::from_utf8_lossy(&stderr)
                    .chars()
                    .take(200)
                    .collect::<String>()
            );
        }
        let mut evidence = Vec::new();
        crate::open_regular(&stage.path().join("evidence.json"))?
            .take(64 * 1024 + 1)
            .read_to_end(&mut evidence)?;
        if evidence.len() > 64 * 1024 {
            bail!("Website snapshot exceeded its size limit");
        }
        let evidence: Value = serde_json::from_slice(&evidence)?;
        if action == "open_link" {
            self.current_url = self.current_url.join(&value)?;
        } else if let Some(page) = evidence.get("page").and_then(Value::as_str) {
            if let Ok(page) = url::Url::parse(page) {
                if page.origin() == self.target.origin() {
                    self.current_url = page;
                }
            }
        }
        self.history.push((action.to_owned(), value));
        let screenshot = crate::read_image(&stage.path().join("reference.png"))?;
        if screenshot.len() > 3 * 1024 * 1024 {
            bail!("Website screenshot exceeded its size limit");
        }
        Ok(serde_json::json!({
            "success": true,
            "contentItems": [
                {"type":"inputText", "text": serde_json::to_string(&evidence)?},
                {"type":"inputImage", "imageUrl": format!("data:image/png;base64,{}", crate::providers::base64_encode(&screenshot))}
            ]
        }))
    }
}

fn same_site_link(origin: &url::Url, current: &url::Url, raw: &str) -> Result<url::Url> {
    let link = current.join(raw).context("Invalid page link")?;
    let link = policy::capture_url(link.as_str())?;
    if link.origin() != origin.origin() {
        bail!("The browser may only open links on the original website");
    }
    Ok(link)
}

#[derive(Deserialize)]
struct EvidenceFile {
    version: u32,
    mode: String,
    #[serde(default)]
    navigation: String,
    viewport: Option<Viewport>,
    #[serde(default)]
    dpr: u32,
    #[serde(default)]
    title: String,
    #[serde(default)]
    final_url: String,
    #[serde(default)]
    styles: Vec<Value>,
}

#[derive(Deserialize)]
struct Viewport {
    width: u32,
    height: u32,
}

#[derive(Debug, serde::Serialize)]
pub struct CaptureOutcome {
    pub asset: crate::Asset,
    pub mobile_error: Option<String>,
}

struct Probe {
    port: u16,
    hits: Arc<AtomicUsize>,
    shutdown: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Probe {
    fn start() -> Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let hits = Arc::new(AtomicUsize::new(0));
        let shutdown = Arc::new(AtomicBool::new(false));
        let count = hits.clone();
        let flag = shutdown.clone();
        let thread = thread::spawn(move || {
            let _ = listener.set_nonblocking(false);
            while !flag.load(Ordering::Relaxed) {
                if let Ok((stream, _)) = listener.accept() {
                    count.fetch_add(1, Ordering::Relaxed);
                    drop(stream);
                } else {
                    break;
                }
            }
        });
        Ok(Self {
            port,
            hits,
            shutdown,
            thread: Some(thread),
        })
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::Relaxed)
    }
}

impl Drop for Probe {
    fn drop(&mut self) {
        self.shutdown.store(true, Ordering::Relaxed);
        let _ = std::net::TcpStream::connect(("127.0.0.1", self.port));
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

pub fn egress_check(node: &Path, worker: &Path, cancel: &AtomicBool) -> Result<Value> {
    absolute(node, worker)?;
    let proxy = Proxy::start()?;
    let probe = Probe::start()?;
    let stage = tempfile::tempdir()?;
    let url = format!("http://127.0.0.1:{}/probe", probe.port);
    let env: Vec<_> = std::env::vars().collect();
    let (status, _, _) = runtime::run_command(
        node,
        &[
            worker.to_str().context("Invalid worker path")?,
            "probe",
            &proxy.url(),
            &url,
            "desktop",
            stage.path().to_str().context("Invalid stage")?,
        ],
        stage.path(),
        &env,
        Duration::from_secs(20),
        cancel,
    )?;
    let evidence = read_evidence(stage.path())?;
    let stage_sub = tempfile::tempdir()?;
    let (status_sub, _, _) = runtime::run_command(
        node,
        &[
            worker.to_str().context("Invalid worker path")?,
            "subresource",
            &proxy.url(),
            &url,
            "desktop",
            stage_sub.path().to_str().context("Invalid stage")?,
        ],
        stage_sub.path(),
        &env,
        Duration::from_secs(20),
        cancel,
    )?;
    let sub = read_evidence(stage_sub.path())?;
    let stats = proxy.stats();
    let passed = status.success()
        && status_sub.success()
        && evidence.mode == "probe"
        && evidence.navigation == "blocked"
        && sub.mode == "subresource"
        && probe.hits() == 0
        && stats.blocked >= 1
        && stats.allowed == 0;
    if !passed {
        bail!(
            "Egress check failed. Direct hits: {}. Proxy blocks: {}. Public rendering stays disabled for this attempt and the target page was not opened.",
            probe.hits(),
            stats.blocked
        );
    }
    Ok(serde_json::json!({
        "blocked": true,
        "direct_hits": probe.hits(),
        "proxy_blocks": stats.blocked,
        "allowed": stats.allowed,
    }))
}

pub fn capture_public(
    library: &mut Library,
    node: &Path,
    worker: &Path,
    url: &str,
    mobile: bool,
    cancel: &AtomicBool,
) -> Result<CaptureOutcome> {
    let target = policy::capture_url(url)?;
    egress_check(node, worker, cancel)?;
    if cancel.load(Ordering::Relaxed) {
        bail!("Cancelled");
    }
    let asset = render_one(library, node, worker, target.as_str(), false, cancel)?;
    let mobile_error = if mobile {
        match render_one(library, node, worker, target.as_str(), true, cancel) {
            Ok(_) => None,
            Err(error) => Some(error.to_string()),
        }
    } else {
        None
    };
    Ok(CaptureOutcome {
        asset,
        mobile_error,
    })
}

fn render_one(
    library: &mut Library,
    node: &Path,
    worker: &Path,
    url: &str,
    mobile: bool,
    cancel: &AtomicBool,
) -> Result<crate::Asset> {
    let proxy = Proxy::start()?;
    let stage = tempfile::tempdir()?;
    let mode = if mobile { "mobile" } else { "desktop" };
    let env: Vec<_> = std::env::vars().collect();
    let (status, _, stderr) = runtime::run_command(
        node,
        &[
            worker.to_str().context("Invalid worker path")?,
            "capture",
            &proxy.url(),
            url,
            mode,
            stage.path().to_str().context("Invalid stage")?,
        ],
        stage.path(),
        &env,
        Duration::from_secs(30),
        cancel,
    )?;
    if !status.success() {
        bail!(
            "Capture failed before a reference was saved. {}",
            String::from_utf8_lossy(&stderr)
                .chars()
                .take(180)
                .collect::<String>()
        );
    }
    let evidence = read_evidence(stage.path())?;
    let expected = if mobile { (390, 844) } else { (1440, 900) };
    let viewport = evidence.viewport.context("Missing viewport")?;
    if evidence.version != 2
        || evidence.mode != "capture"
        || evidence.dpr != 1
        || viewport.width != expected.0
        || viewport.height == 0
        || viewport.height > 8000
        || evidence.styles.len() > 16
    {
        bail!("Invalid capture evidence");
    }
    let final_url = policy::capture_url(&evidence.final_url)?;
    let bytes = read_image(&stage.path().join("reference.png"))?;
    if bytes.len() > 15 * 1024 * 1024 {
        bail!("Screenshot exceeds the 15 MiB capture limit");
    }
    let title = if evidence.title.trim().is_empty() {
        final_url.host_str().unwrap_or("Website").to_owned()
    } else {
        evidence.title
    };
    let mut stored: Value = serde_json::from_slice(&fs::read(stage.path().join("evidence.json"))?)?;
    if let Some(object) = stored.as_object_mut() {
        object.insert(
            "proxy_blocks".into(),
            serde_json::json!(proxy.stats().blocked),
        );
    }
    library.import_visual(&title, &bytes, "web", final_url.as_str(), &stored)
}

fn read_evidence(dir: &Path) -> Result<EvidenceFile> {
    let mut bytes = Vec::new();
    crate::open_regular(&dir.join("evidence.json"))?
        .take(128 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 128 * 1024 {
        bail!("Capture evidence exceeds its size limit");
    }
    Ok(serde_json::from_slice(&bytes)?)
}

fn absolute(node: &Path, worker: &Path) -> Result<()> {
    if !node.is_absolute() || !worker.is_absolute() {
        bail!("Use absolute paths for Node and the capture worker");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loopback_never_reaches_the_browser() {
        let dir = tempfile::tempdir().unwrap();
        let mut library = Library::open(dir.path().to_owned()).unwrap();
        let error = capture_public(
            &mut library,
            Path::new("/usr/local/bin/node"),
            Path::new("/tmp/worker.mjs"),
            "http://127.0.0.1/secret",
            false,
            &AtomicBool::new(false),
        )
        .unwrap_err();
        assert!(error.to_string().contains("not available"));
        assert_eq!(library.list("", "all", 10).unwrap().len(), 0);
    }

    #[test]
    fn browser_links_stay_on_the_original_public_origin() {
        let origin = url::Url::parse("https://example.com/products/one").unwrap();
        let current = url::Url::parse("https://example.com/products/one").unwrap();
        let same_site = same_site_link(&origin, &current, "/about").unwrap();
        assert_eq!(same_site.as_str(), "https://example.com/about");
        assert!(same_site_link(&origin, &current, "https://other.example/about").is_err());
        assert!(same_site_link(&origin, &current, "http://example.com/about").is_err());
        assert!(same_site_link(&origin, &current, "https://user@example.com/about").is_err());
    }
}
