use anyhow::{bail, Context, Result};
use oyd_library::{connect, default_root, Library};
use serde_json::{json, Value};
use std::io::{Read, Write};

fn read_message() -> Result<Value> {
    let mut len_buf = [0u8; 4];
    std::io::stdin()
        .read_exact(&mut len_buf)
        .context("Capture host closed")?;
    let len = u32::from_le_bytes(len_buf) as usize;
    if len == 0 || len > 12_000_000 {
        bail!("Capture message is outside the size limit");
    }
    let mut bytes = vec![0u8; len];
    std::io::stdin().read_exact(&mut bytes)?;
    serde_json::from_slice(&bytes).context("Capture message was not valid JSON")
}

fn write_message(value: &Value) -> Result<()> {
    let bytes = serde_json::to_vec(value)?;
    if bytes.len() > 1_000_000 {
        bail!("Capture response is too large");
    }
    let mut out = std::io::stdout().lock();
    out.write_all(&(bytes.len() as u32).to_le_bytes())?;
    out.write_all(&bytes)?;
    out.flush()?;
    Ok(())
}

fn library() -> Result<Library> {
    let root = match std::env::var_os("OYD_LIBRARY") {
        Some(path) => {
            let path = std::path::PathBuf::from(path);
            if !path.is_absolute() {
                bail!("OYD_LIBRARY must be an absolute path");
            }
            path
        }
        None => default_root()?,
    };
    Library::open(root)
}

fn main() {
    let response = match handle() {
        Ok(value) => value,
        Err(error) => json!({"ok": false, "error": error.to_string()}),
    };
    let _ = write_message(&response);
}

fn handle() -> Result<Value> {
    let message = read_message()?;
    let op = message
        .get("op")
        .and_then(Value::as_str)
        .unwrap_or("capture");
    let mut library = library()?;
    match op {
        "collections" => {
            let collections = library
                .collections()?
                .into_iter()
                .map(|item| json!({"id": item.id, "name": item.name}))
                .collect::<Vec<_>>();
            Ok(json!({
                "ok": true,
                "collections": collections,
                "library": library.root.display().to_string(),
                "library_kind": connect::library_kind(&library.root),
            }))
        }
        "capture" => {
            let saved = connect::save_browser_capture(&mut library, &message)?;
            Ok(json!({
                "ok": true,
                "id": saved.asset.id,
                "title": saved.asset.title,
                "duplicate": saved.duplicate,
                "library": library.root.display().to_string(),
                "library_kind": connect::library_kind(&library.root),
            }))
        }
        "prepare" => {
            let id = message.get("id").and_then(Value::as_str).unwrap_or("");
            let task = library.prepare_analysis(id)?;
            Ok(
                json!({"ok": true, "task_id": task.id, "status": task.status, "authorized": task.authorized}),
            )
        }
        _ => bail!("Unknown capture request"),
    }
}
