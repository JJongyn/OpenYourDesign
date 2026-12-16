use crate::{read_image, Asset, Library};
use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::{
    io::Read,
    os::unix::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

struct Group(Child);

impl Drop for Group {
    fn drop(&mut self) {
        // The child starts a dedicated process group. Chromium descendants receive
        // the same termination signal if the worker times out.
        unsafe { libc::kill(-(self.0.id() as i32), libc::SIGKILL) };
        let _ = self.0.wait();
    }
}

#[derive(Deserialize)]
struct Viewport {
    width: u32,
    height: u32,
}

#[derive(Deserialize)]
struct Evidence {
    version: u32,
    fixture: String,
    viewport: Viewport,
    dpr: u32,
    styles: Vec<Style>,
}

#[derive(Deserialize)]
struct Style {
    id: String,
    element: String,
    rect: [f64; 4],
    computed: std::collections::BTreeMap<String, String>,
}

pub fn capture_fixture(
    library: &mut Library,
    node: &Path,
    worker: &Path,
    name: &str,
    mobile: bool,
) -> Result<Asset> {
    let title = match name {
        "botanical" => "Botanical fieldnotes",
        "forma" => "Forma objects",
        "after" => "After hours",
        _ => bail!("Unknown offline fixture"),
    };
    if !node.is_absolute() || !worker.is_absolute() {
        bail!("Use absolute paths for the local Node binary and capture worker");
    }
    let stage = tempfile::tempdir_in(&library.root)?;
    let child = Command::new(node)
        .arg(worker)
        .arg(name)
        .arg(if mobile { "mobile" } else { "desktop" })
        .arg(stage.path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .context("Could not start Node capture worker")?;
    let mut group = Group(child);
    let start = Instant::now();
    loop {
        if let Some(status) = group.0.try_wait()? {
            if !status.success() {
                bail!("Offline capture failed. Check the Playwright Chromium installation.");
            }
            break;
        }
        if start.elapsed() > Duration::from_secs(16) {
            bail!("Offline capture timed out");
        }
        std::thread::sleep(Duration::from_millis(35));
    }
    let mut bytes = Vec::new();
    crate::open_regular(&stage.path().join("evidence.json"))?
        .take(128 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 128 * 1024 {
        bail!("Capture evidence exceeds its size limit");
    }
    let evidence: Evidence = serde_json::from_slice(&bytes)?;
    let dimensions = if mobile { (390, 844) } else { (1440, 900) };
    if evidence.version != 1
        || evidence.dpr != 1
        || evidence.fixture != name
        || (evidence.viewport.width, evidence.viewport.height) != dimensions
        || evidence.styles.is_empty()
        || evidence.styles.len() > 32
    {
        bail!("Invalid capture evidence");
    }
    for (i, style) in evidence.styles.iter().enumerate() {
        if style.id != format!("css-{}", i + 1)
            || style.element.len() > 20
            || style.rect.iter().any(|value| !value.is_finite())
            || style.computed.len() > 20
            || style
                .computed
                .iter()
                .any(|(key, value)| key.len() > 40 || value.len() > 800)
        {
            bail!("Invalid computed style evidence");
        }
    }
    let screenshot = read_image(&stage.path().join("reference.png"))?;
    let image =
        image::ImageReader::with_format(std::io::Cursor::new(&screenshot), image::ImageFormat::Png);
    if image.into_dimensions()? != dimensions {
        bail!("Unexpected screenshot dimensions");
    }
    library.import_visual(
        title,
        &screenshot,
        "web",
        &format!("https://fixture.invalid/{name}"),
        &serde_json::from_slice(&bytes)?,
    )
}
