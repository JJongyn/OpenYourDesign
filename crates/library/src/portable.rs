use crate::{open_regular, read_image, render, sha, value, write_new, Asset, Changes, Library};
use anyhow::{bail, Context, Result};
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    version: u32,
    design_sha256: String,
    reference_sha256: Option<String>,
}

fn bounded(path: &Path, max: u64) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_regular(path)?.take(max + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > max {
        bail!("Portable file exceeds its size limit");
    }
    Ok(bytes)
}

fn validate_hash(hash: &str) -> Result<()> {
    if hash.len() != 64
        || !hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        bail!("Invalid reference hash");
    }
    Ok(())
}

fn blob(root: &Path, hash: &str) -> Result<PathBuf> {
    validate_hash(hash)?;
    Ok(root.join("blobs").join(&hash[..2]).join(hash))
}

fn directory(dest: &Path, fill: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    let parent = dest
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let stage = tempfile::tempdir_in(parent)?;
    fill(stage.path())?;
    renaming(stage.path(), dest)?;
    fs::File::open(parent)?.sync_all()?;
    Ok(())
}

#[cfg(target_os = "macos")]
fn renaming(from: &Path, to: &Path) -> Result<()> {
    use std::os::unix::ffi::OsStrExt;
    let from = std::ffi::CString::new(from.as_os_str().as_bytes())?;
    let to = std::ffi::CString::new(to.as_os_str().as_bytes())?;
    if unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_EXCL) } != 0 {
        return Err(std::io::Error::last_os_error())
            .context("Could not publish directory. Choose a new destination.");
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn renaming(_from: &Path, _to: &Path) -> Result<()> {
    bail!("Atomic directory exports currently require macOS")
}

pub fn pack(lib: &Library, asset: &Asset, dest: &Path) -> Result<()> {
    directory(dest, |stage| {
        let design = serde_json::to_vec_pretty(asset)?;
        let manifest = Manifest {
            version: 1,
            design_sha256: sha(&design),
            reference_sha256: asset.hash.clone(),
        };
        write_new(&stage.join("design.json"), &design)?;
        write_new(
            &stage.join("manifest.json"),
            &serde_json::to_vec_pretty(&manifest)?,
        )?;
        write_new(
            &stage.join("DESIGN.md"),
            render(asset, "design-md")?.as_bytes(),
        )?;
        write_new(
            &stage.join("tokens.json"),
            render(asset, "tokens")?.as_bytes(),
        )?;
        if let Some(prompt) = &asset.prompt {
            let name = if asset.kind == "image" {
                "image-prompt.txt"
            } else {
                "prompt.txt"
            };
            write_new(&stage.join(name), prompt.as_bytes())?;
        }
        if let Some(hash) = &asset.hash {
            let bytes = read_image(&blob(&lib.root, hash)?)?;
            if &sha(&bytes) != hash {
                bail!("Stored reference failed integrity validation");
            }
            write_new(&stage.join("reference"), &bytes)?;
        }
        Ok(())
    })
}

pub fn import_pack(lib: &mut Library, dir: &Path) -> Result<Asset> {
    let manifest: Manifest = serde_json::from_slice(&bounded(&dir.join("manifest.json"), 4096)?)?;
    if manifest.version != 1 {
        bail!("Unsupported pack version");
    }
    let design = bounded(&dir.join("design.json"), 256 * 1024)?;
    if sha(&design) != manifest.design_sha256 {
        bail!("Design hash mismatch");
    }
    let incoming: Asset = serde_json::from_slice(&design)?;
    value(&incoming.title, 240, true)?;
    value(&incoming.note, 8000, false)?;
    value(&incoming.tags, 500, false)?;
    if !matches!(incoming.kind.as_str(), "image" | "web")
        || incoming.source.len() > 2048
        || incoming.source.chars().any(char::is_control)
    {
        bail!("Invalid design metadata");
    }
    if !incoming.source.is_empty() {
        let url = url::Url::parse(&incoming.source)?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            bail!("Invalid source URL");
        }
    }
    let revision = match (&incoming.summary, &incoming.prompt, &incoming.origin) {
        (Some(summary), Some(prompt), Some(origin)) if crate::allowed_origin(origin) => Some((
            value(summary, 3000, true)?,
            value(prompt, 12000, true)?,
            origin.as_str(),
        )),
        (None, None, None) => None,
        _ => bail!("Invalid design revision"),
    };
    let a = if let Some(hash) = manifest.reference_sha256 {
        validate_hash(&hash)?;
        let bytes = read_image(&dir.join("reference"))?;
        if sha(&bytes) != hash {
            bail!("Reference hash mismatch");
        }
        // Portable CSS evidence is untrusted. Pixel evidence is recomputed on import.
        lib.import_visual(
            &incoming.title,
            &bytes,
            &incoming.kind,
            &incoming.source,
            &serde_json::json!({"imported_pack":true}),
        )?
    } else {
        if incoming.kind != "web" {
            bail!("Image pack is missing its reference");
        }
        lib.save_link(&incoming.title, &incoming.source)?
    };
    let a = lib.update(
        &a.id,
        Changes {
            tags: Some(incoming.tags),
            note: Some(incoming.note),
            favorite: Some(incoming.favorite),
            ..Changes::default()
        },
    )?;
    match revision {
        Some((summary, prompt, origin)) => lib.revise(&a.id, summary, prompt, origin),
        None => Ok(a),
    }
}

fn copy_library_files(db: &Connection, src: &Path, dest: &Path) -> Result<()> {
    let mut stmt = db.prepare("SELECT hash FROM blobs ORDER BY hash")?;
    let hashes = stmt.query_map([], |row| row.get::<_, String>(0))?;
    fs::create_dir_all(dest.join("blobs"))?;
    fs::create_dir_all(dest.join("thumbnails"))?;
    for hash in hashes {
        let hash = hash?;
        let bytes = read_image(&blob(src, &hash)?)?;
        if sha(&bytes) != hash {
            bail!("Original failed backup integrity validation");
        }
        let path = blob(dest, &hash)?;
        fs::create_dir_all(path.parent().context("Invalid blob directory")?)?;
        write_new(&path, &bytes)?;
        let thumb = read_image(&src.join("thumbnails").join(&hash))?;
        write_new(&dest.join("thumbnails").join(&hash), &thumb)?;
    }
    Ok(())
}

pub fn backup(lib: &Library, dest: &Path) -> Result<()> {
    directory(dest, |stage| {
        let snapshot = stage.join("library.sqlite3");
        lib.db.backup(rusqlite::MAIN_DB, &snapshot, None)?;
        let db = Connection::open_with_flags(&snapshot, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        copy_library_files(&db, &lib.root, stage)?;
        write_new(&stage.join("backup-version"), b"4\n")?;
        Ok(())
    })
}

pub fn restore(snapshot: &Path, dest: &Path) -> Result<()> {
    let version = bounded(&snapshot.join("backup-version"), 16)?;
    if version != b"1\n" && version != b"2\n" && version != b"3\n" && version != b"4\n" {
        bail!("Unsupported backup version");
    }
    directory(dest, |stage| {
        let source = snapshot.join("library.sqlite3");
        if !open_regular(&source)?.metadata()?.is_file() {
            bail!("Backup database is missing");
        }
        let db = Connection::open_with_flags(source, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        db.execute_batch("PRAGMA trusted_schema=OFF; PRAGMA query_only=ON;")?;
        let check: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        if check != "ok" {
            bail!("Backup database failed integrity check");
        }
        let version: u32 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version != 1 && version != 2 && version != 3 && version != 4 {
            bail!("Unsupported backup database version");
        }
        db.backup(rusqlite::MAIN_DB, stage.join("library.sqlite3"), None)?;
        let saved = Connection::open_with_flags(
            stage.join("library.sqlite3"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        copy_library_files(&saved, snapshot, stage)
    })
}
