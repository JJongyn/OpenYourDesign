pub mod analysis;
pub mod capture;
mod codex_app;
pub mod connect;
pub mod context;
pub mod egress;
pub mod intelligence;
pub mod jobs;
pub mod keychain;
pub mod kits;
pub mod migrate;
pub mod policy;
pub mod portable;
pub mod providers;
pub mod runtime;
pub mod style;
pub mod web;
use anyhow::{bail, Context, Result};
use image::{ImageDecoder, ImageFormat, ImageReader};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{Cursor, Read, Write},
    path::{Path, PathBuf},
};
use uuid::Uuid;

pub const MAX_BYTES: usize = 30 * 1024 * 1024;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Asset {
    pub id: String,
    pub title: String,
    pub kind: String,
    pub source: String,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub palette: Vec<String>,
    pub tags: String,
    pub note: String,
    pub favorite: bool,
    pub deleted: bool,
    pub collection: Option<String>,
    pub revision: Option<String>,
    pub summary: Option<String>,
    pub prompt: Option<String>,
    pub origin: Option<String>,
    pub evidence: serde_json::Value,
    pub created: String,
    #[serde(default = "unknown_type")]
    pub design_type: String,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub prompt_version: Option<String>,
    #[serde(default)]
    pub input_hash: Option<String>,
    #[serde(default)]
    pub schema_version: Option<String>,
    #[serde(default = "empty_object")]
    pub analysis: serde_json::Value,
    #[serde(default = "empty_object")]
    pub prompts: serde_json::Value,
    #[serde(skip)]
    hash: Option<String>,
}

fn unknown_type() -> String {
    "unknown".into()
}

fn empty_object() -> serde_json::Value {
    serde_json::json!({})
}

pub fn allowed_origin(origin: &str) -> bool {
    matches!(
        origin,
        "manual"
            | "fixture"
            | "deterministic"
            | "codex"
            | "claude"
            | "openai"
            | "anthropic"
            | "copilot"
            | "composed"
    )
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct Changes {
    pub title: Option<String>,
    pub tags: Option<String>,
    pub note: Option<String>,
    pub favorite: Option<bool>,
    pub deleted: Option<bool>,
    pub collection: Option<String>,
    #[serde(default)]
    pub design_type: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
}

#[derive(Serialize)]
pub struct Collection {
    pub id: String,
    pub name: String,
}

#[derive(Serialize)]
pub struct Share {
    pub id: String,
    pub name: String,
    pub shared: bool,
    pub preview: bool,
}

#[derive(Serialize)]
pub struct Revision {
    pub id: String,
    parent: Option<String>,
    pub origin: String,
    summary: String,
    prompt: String,
    created: String,
    #[serde(default)]
    pub provider: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub prompt_version: Option<String>,
    #[serde(default)]
    pub input_hash: Option<String>,
    #[serde(default)]
    pub schema_version: Option<String>,
    #[serde(default = "empty_object")]
    pub analysis: serde_json::Value,
    #[serde(default = "empty_object")]
    pub prompts: serde_json::Value,
}

pub struct RevisionWrite<'a> {
    pub summary: &'a str,
    pub prompt: &'a str,
    pub origin: &'a str,
    pub provider: Option<&'a str>,
    pub model: Option<&'a str>,
    pub prompt_version: Option<&'a str>,
    pub input_hash: Option<&'a str>,
    pub schema_version: Option<&'a str>,
    pub analysis: &'a serde_json::Value,
    pub prompts: &'a serde_json::Value,
}

pub struct Library {
    pub root: PathBuf,
    db: Connection,
}

pub fn default_root() -> Result<PathBuf> {
    Ok(
        PathBuf::from(std::env::var_os("HOME").context("Home directory unavailable")?)
            .join("Library/Application Support/app.openyourdesign.library"),
    )
}

fn asset(row: &Row<'_>) -> rusqlite::Result<Asset> {
    let json = |column| -> rusqlite::Result<String> { row.get(column) };
    Ok(Asset {
        id: row.get("id")?,
        title: row.get("title")?,
        kind: row.get("kind")?,
        source: row.get("source")?,
        hash: row.get("hash")?,
        width: row.get("width")?,
        height: row.get("height")?,
        palette: serde_json::from_str(&json("palette")?).unwrap_or_default(),
        tags: row.get("tags")?,
        note: row.get("note")?,
        favorite: row.get("favorite")?,
        deleted: row.get("deleted")?,
        collection: row.get("collection")?,
        revision: row.get("revision")?,
        summary: row.get("summary")?,
        prompt: row.get("prompt")?,
        origin: row.get("origin")?,
        evidence: serde_json::from_str(&json("evidence")?).unwrap_or_default(),
        created: row.get("created")?,
        design_type: row
            .get::<_, Option<String>>("design_type")?
            .unwrap_or_else(unknown_type),
        provider: row.get("provider")?,
        model: row.get("model")?,
        prompt_version: row.get("prompt_version")?,
        input_hash: row.get("input_hash")?,
        schema_version: row.get("schema_version")?,
        analysis: serde_json::from_str(&json("analysis").unwrap_or_else(|_| "{}".into()))
            .unwrap_or_else(|_| empty_object()),
        prompts: serde_json::from_str(&json("prompts").unwrap_or_else(|_| "{}".into()))
            .unwrap_or_else(|_| empty_object()),
    })
}

fn index(db: &Connection, id: &str) -> Result<()> {
    db.execute("DELETE FROM search WHERE id=?1", [id])?;
    db.execute("INSERT INTO search SELECT id,title||' '||tags||' '||note||' '||source||' '||coalesce(summary,'')||' '||coalesce(prompt,'')||' '||coalesce(design_type,'')||' '||coalesce(analysis,'') FROM designs WHERE id=?1", [id])?;
    Ok(())
}

fn value(input: &str, max: usize, required: bool) -> Result<&str> {
    let input = input.trim();
    if (required && input.is_empty()) || input.chars().count() > max || input.contains('\0') {
        bail!(
            "Enter {} characters or fewer{}",
            max,
            if required { " (required)" } else { "" }
        );
    }
    Ok(input)
}

pub(crate) fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn open_regular(path: &Path) -> Result<File> {
    #[cfg(unix)]
    use std::os::unix::fs::OpenOptionsExt;
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        bail!("Choose a regular image file");
    }
    Ok(file)
}

pub fn read_image(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    open_regular(path)?
        .take((MAX_BYTES + 1) as u64)
        .read_to_end(&mut bytes)?;
    if bytes.len() > MAX_BYTES {
        bail!("Image exceeds the 30 MiB limit");
    }
    Ok(bytes)
}

pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(bytes)?;
    file.as_file().sync_all()?;
    file.persist_noclobber(path)
        .context("Cannot write export. Choose a new filename.")?;
    File::open(parent)?.sync_all()?;
    Ok(())
}

fn write_blob(path: &Path, bytes: &[u8]) -> Result<()> {
    if path.is_file() {
        return Ok(());
    }
    match write_new(path, bytes) {
        Ok(()) => Ok(()),
        Err(_) if path.is_file() => Ok(()),
        Err(error) => Err(error),
    }
}

impl Library {
    pub fn open(root: PathBuf) -> Result<Self> {
        fs::create_dir_all(root.join("blobs"))?;
        fs::create_dir_all(root.join("thumbnails"))?;
        let mut db = Connection::open(root.join("library.sqlite3"))?;
        db.busy_timeout(std::time::Duration::from_secs(5))?;
        db.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=FULL; PRAGMA foreign_keys=ON;",
        )?;
        let version: u32 = db.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version == 1 {
            db.execute_batch("PRAGMA foreign_keys=OFF;")?;
        }
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        match version {
            0 => tx.execute_batch(include_str!("schema.sql"))?,
            1 => {
                migrate::apply(&tx)?;
                migrate::apply_v3(&tx)?;
                migrate::apply_v4(&tx)?;
            }
            2 => {
                migrate::apply_v3(&tx)?;
                migrate::apply_v4(&tx)?;
            }
            3 => migrate::apply_v4(&tx)?,
            4 => {}
            _ => bail!("This library requires a newer version of OpenYourDesign"),
        }
        tx.commit()?;
        db.execute_batch("PRAGMA foreign_keys=ON;")?;
        jobs::interrupt_abandoned(&db)?;
        Ok(Self { root, db })
    }

    pub fn read_only(root: PathBuf) -> Result<Self> {
        let db = Connection::open_with_flags(
            root.join("library.sqlite3"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        db.busy_timeout(std::time::Duration::from_secs(3))?;
        db.execute_batch("PRAGMA query_only=ON; PRAGMA trusted_schema=OFF;")?;
        Ok(Self { root, db })
    }

    pub fn import_path(&mut self, path: &Path) -> Result<Asset> {
        let title = path
            .file_stem()
            .context("Invalid filename")?
            .to_string_lossy();
        self.import_image(&title, &read_image(path)?)
    }

    pub fn import_image(&mut self, title: &str, bytes: &[u8]) -> Result<Asset> {
        self.import_visual(title, bytes, "image", "", &serde_json::json!({}))
    }

    pub fn import_visual(
        &mut self,
        title: &str,
        bytes: &[u8],
        kind: &str,
        source: &str,
        evidence: &serde_json::Value,
    ) -> Result<Asset> {
        let title = value(title, 240, true)?;
        if bytes.len() > MAX_BYTES {
            bail!("Image exceeds the 30 MiB limit");
        }
        let format = image::guess_format(bytes).context("Choose a PNG, JPEG or WebP image")?;
        let mime = match format {
            ImageFormat::Png => "image/png",
            ImageFormat::Jpeg => "image/jpeg",
            ImageFormat::WebP => "image/webp",
            _ => bail!("Choose a PNG, JPEG or WebP image"),
        };
        let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
        let mut limits = image::Limits::default();
        limits.max_image_width = Some(16_384);
        limits.max_image_height = Some(16_384);
        limits.max_alloc = Some(256 * 1024 * 1024);
        reader.limits(limits);
        let mut decoder = reader.into_decoder().context("Invalid image")?;
        let (w, h) = decoder.dimensions();
        if u64::from(w) * u64::from(h) > 40_000_000 {
            bail!("Image exceeds the 40 megapixel limit");
        }
        let orientation = decoder.orientation()?;
        let mut image =
            image::DynamicImage::from_decoder(decoder).context("Image could not be decoded")?;
        image.apply_orientation(orientation);
        let (w, h) = (image.width(), image.height());
        let colors = palette(&image);
        let hash = sha(bytes);
        if kind == "web"
            && evidence.get("mode").and_then(serde_json::Value::as_str) == Some("capture")
        {
            let duplicate = self
                .db
                .query_row(
                    "SELECT id FROM assets WHERE kind='web' AND source=?1 AND hash=?2 AND deleted=0 ORDER BY created DESC LIMIT 1",
                    params![source, hash],
                    |row| row.get::<_, String>(0),
                )
                .optional()?;
            if let Some(id) = duplicate {
                // Identical pixels can still carry richer measurements after a worker update.
                if evidence["styles"].as_array().is_some_and(|s| !s.is_empty()) {
                    self.db.execute(
                        "UPDATE assets SET evidence=?1 WHERE id=?2 AND deleted=0",
                        params![evidence.to_string(), id],
                    )?;
                }
                return self.get(&id, false);
            }
        }
        let mut thumbnail = Cursor::new(Vec::new());
        image
            .thumbnail(640, 460)
            .write_to(&mut thumbnail, ImageFormat::Png)?;
        let id = Uuid::new_v4().to_string();
        let bucket = self.root.join("blobs").join(&hash[..2]);
        fs::create_dir_all(&bucket)?;
        File::open(self.root.join("blobs"))?.sync_all()?;
        write_blob(&bucket.join(&hash), bytes)?;
        write_blob(
            &self.root.join("thumbnails").join(&hash),
            &thumbnail.into_inner(),
        )?;
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT OR IGNORE INTO blobs VALUES (?1,?2,?3)",
            params![hash, mime, bytes.len() as i64],
        )?;
        tx.execute("INSERT INTO assets(id,title,kind,source,hash,width,height,palette,evidence) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
            params![id,title,kind,source,hash,w,h,serde_json::to_string(&colors)?,evidence.to_string()])?;
        index(&tx, &id)?;
        tx.commit()?;
        self.get(&id, false)
    }

    pub fn save_link(&mut self, title: &str, source: &str) -> Result<Asset> {
        let title = value(title, 240, true)?;
        let source = value(source, 2048, true)?;
        let url = url::Url::parse(source).context("Enter a valid HTTP or HTTPS URL")?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
        {
            bail!("Enter an HTTP or HTTPS URL without credentials");
        }
        let id = Uuid::new_v4().to_string();
        let tx = self.db.transaction()?;
        tx.execute(
            "INSERT INTO assets(id,title,kind,source) VALUES(?1,?2,'web',?3)",
            params![id, title, url.as_str()],
        )?;
        index(&tx, &id)?;
        tx.commit()?;
        self.get(&id, false)
    }

    pub fn get(&self, id: &str, include_trash: bool) -> Result<Asset> {
        Uuid::parse_str(id).context("Invalid design ID")?;
        self.db
            .query_row(
                "SELECT * FROM designs WHERE id=?1 AND (deleted=0 OR ?2)",
                params![id, include_trash],
                asset,
            )
            .optional()?
            .context("Design not found")
    }

    pub fn list(&self, query: &str, scope: &str, limit: u32) -> Result<Vec<Asset>> {
        self.search(query, scope, limit, 0, "", "")
    }

    pub fn search(
        &self,
        query: &str,
        scope: &str,
        limit: u32,
        offset: u32,
        design_type: &str,
        color: &str,
    ) -> Result<Vec<Asset>> {
        let query = value(query, 240, false)?;
        let design_type = value(design_type, 32, false)?;
        let color = value(color, 32, false)?;
        if !design_type.is_empty() && !intelligence::DESIGN_TYPES.contains(&design_type) {
            bail!("Unknown design type");
        }
        let limit = limit.clamp(1, 1000);
        let offset = offset.min(10_000);
        let (predicate, term) = if query.chars().count() >= 3 {
            (
                "id IN (SELECT id FROM search WHERE search MATCH ?3)",
                format!("\"{}\"", query.replace('"', "\"\"")),
            )
        } else {
            (
                "(?3='' OR id IN (SELECT id FROM search WHERE instr(lower(terms), lower(?3))>0))",
                query.to_owned(),
            )
        };
        let sql = format!("SELECT * FROM designs WHERE deleted=(?1='trash') AND
           (?1 IN ('all','trash') OR (?1='favorites' AND favorite=1) OR (?1='inbox' AND revision IS NULL)
           OR kind=?1 OR collection=?1) AND (?4='' OR design_type=?4) AND (?5='' OR instr(upper(palette), upper(?5))>0)
           AND {predicate} ORDER BY created DESC, (SELECT rowid FROM assets WHERE assets.id=designs.id) DESC LIMIT ?2 OFFSET ?6");
        let mut stmt = self.db.prepare(&sql)?;
        let rows = stmt.query_map(
            params![scope, limit, term, design_type, color, offset],
            asset,
        )?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn update(&mut self, id: &str, changes: Changes) -> Result<Asset> {
        Uuid::parse_str(id).context("Invalid design ID")?;
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let current = tx
            .query_row("SELECT * FROM designs WHERE id=?1", [id], asset)
            .optional()?
            .context("Design not found")?;
        let title = value(
            changes.title.as_deref().unwrap_or(&current.title),
            240,
            true,
        )?;
        let note = value(
            changes.note.as_deref().unwrap_or(&current.note),
            8000,
            false,
        )?;
        let tags = value(changes.tags.as_deref().unwrap_or(&current.tags), 500, false)?;
        let mut unique = std::collections::HashSet::new();
        let tags = tags
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty() && unique.insert(s.to_lowercase()))
            .collect::<Vec<_>>()
            .join(", ");
        let collection = changes
            .collection
            .clone()
            .or(current.collection.clone())
            .filter(|s| !s.is_empty());
        let design_type = changes
            .design_type
            .as_deref()
            .unwrap_or(current.design_type.as_str());
        if !intelligence::DESIGN_TYPES.contains(&design_type) {
            bail!("Unknown design type");
        }
        let source = if let Some(next) = changes.source_url.as_deref() {
            if current.kind != "image" {
                bail!("Attach a page URL to a supplied screenshot");
            }
            policy::capture_url(next)?.to_string()
        } else {
            current.source.clone()
        };
        let deleted = changes.deleted.unwrap_or(current.deleted);
        if current.deleted && !deleted {
            if let Some(hash) = &current.hash {
                let bytes = read_image(&blob_file(&self.root, hash)?)?;
                if &sha(&bytes) != hash {
                    bail!("The stored image failed its checksum and was not restored");
                }
            }
        }
        tx.execute("UPDATE assets SET title=?2,note=?3,tags=?4,favorite=?5,deleted=?6,collection=?7,design_type=?8,source=?9 WHERE id=?1",
          params![id,title,note,tags,changes.favorite.unwrap_or(current.favorite),deleted,collection,design_type,source])?;
        index(&tx, id)?;
        let favorite = changes.favorite.unwrap_or(current.favorite);
        let favorite_changed = changes.favorite.is_some() && favorite != current.favorite;
        tx.commit()?;
        if favorite_changed {
            if let Ok(asset) = self.get(id, true) {
                let _ = self.note_favorite(&asset, favorite);
            }
        }
        self.get(id, true)
    }

    pub fn collections(&self) -> Result<Vec<Collection>> {
        let mut stmt = self
            .db
            .prepare("SELECT id,name FROM collections ORDER BY name COLLATE NOCASE")?;
        let rows = stmt.query_map([], |r| {
            Ok(Collection {
                id: r.get(0)?,
                name: r.get(1)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn create_collection(&self, name: &str) -> Result<Collection> {
        let name = value(name, 80, true)?.to_owned();
        let id = Uuid::new_v4().to_string();
        self.db
            .execute("INSERT INTO collections VALUES (?1,?2)", params![id, name])
            .map_err(collection_name_error)?;
        Ok(Collection { id, name })
    }

    pub fn rename_collection(&mut self, id: &str, name: &str) -> Result<Collection> {
        Uuid::parse_str(id).context("Invalid collection")?;
        let name = value(name, 80, true)?.to_owned();
        let changed = self
            .db
            .execute(
                "UPDATE collections SET name=?2 WHERE id=?1",
                params![id, name],
            )
            .map_err(collection_name_error)?;
        if changed == 0 {
            bail!("Collection not found");
        }
        Ok(Collection {
            id: id.to_owned(),
            name,
        })
    }

    /// References in the collection stay in the library without a collection.
    pub fn delete_collection(&mut self, id: &str) -> Result<()> {
        Uuid::parse_str(id).context("Invalid collection")?;
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        tx.execute(
            "UPDATE assets SET collection=NULL WHERE collection=?1",
            [id],
        )?;
        tx.execute("DELETE FROM shares WHERE collection=?1", [id])?;
        if tx.execute("DELETE FROM collections WHERE id=?1", [id])? == 0 {
            bail!("Collection not found");
        }
        tx.commit()?;
        Ok(())
    }

    pub fn empty_trash(&mut self) -> Result<usize> {
        let ids = {
            let mut stmt = self.db.prepare("SELECT id FROM assets WHERE deleted=1")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            rows.collect::<rusqlite::Result<Vec<_>>>()?
        };
        for id in &ids {
            self.purge(id)?;
        }
        Ok(ids.len())
    }

    pub fn set_share(&mut self, id: &str, shared: bool, preview: bool) -> Result<()> {
        Uuid::parse_str(id).context("Invalid collection")?;
        if !self.collections()?.iter().any(|item| item.id == id) {
            bail!("Collection not found");
        }
        let preview = shared && preview;
        self.db.execute(
            "INSERT INTO shares(collection, shared, preview) VALUES(?1,?2,?3)
             ON CONFLICT(collection) DO UPDATE SET shared=excluded.shared, preview=excluded.preview",
            params![id, i64::from(shared), i64::from(preview)],
        )?;
        Ok(())
    }

    pub fn shares(&self) -> Result<Vec<Share>> {
        let mut stmt = self.db.prepare(
            "SELECT c.id, c.name, coalesce(s.shared, 0), coalesce(s.preview, 0)
             FROM collections c LEFT JOIN shares s ON s.collection = c.id
             ORDER BY c.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Share {
                id: row.get(0)?,
                name: row.get(1)?,
                shared: row.get::<_, i64>(2)? == 1,
                preview: row.get::<_, i64>(3)? == 1,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn is_shared(&self, id: &str) -> Result<bool> {
        Ok(self
            .db
            .query_row(
                "SELECT shared FROM shares WHERE collection=?1",
                [id],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
            .unwrap_or(0)
            == 1)
    }

    pub fn preview_shared(&self, id: &str) -> Result<bool> {
        Ok(self
            .db
            .query_row(
                "SELECT preview FROM shares WHERE collection=?1 AND shared=1",
                [id],
                |row| row.get::<_, i64>(0),
            )
            .optional()?
            .unwrap_or(0)
            == 1)
    }

    pub fn thumbnail(&self, id: &str) -> Result<Option<Vec<u8>>> {
        self.get(id, true)?
            .hash
            .map(|hash| {
                if hash.len() != 64 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
                    bail!("Invalid blob hash");
                }
                read_image(&self.root.join("thumbnails").join(hash))
            })
            .transpose()
    }

    pub fn revise(&mut self, id: &str, summary: &str, prompt: &str, origin: &str) -> Result<Asset> {
        if !matches!(origin, "manual" | "fixture") {
            bail!("Analysis provider unavailable");
        }
        self.revise_with(
            id,
            RevisionWrite {
                summary,
                prompt,
                origin,
                provider: None,
                model: None,
                prompt_version: None,
                input_hash: None,
                schema_version: None,
                analysis: &serde_json::json!({}),
                prompts: &serde_json::json!({}),
            },
        )
    }

    pub fn revise_with(&mut self, id: &str, write: RevisionWrite<'_>) -> Result<Asset> {
        let summary = value(write.summary, 3000, true)?.to_owned();
        let prompt = value(write.prompt, 12000, true)?.to_owned();
        if !allowed_origin(write.origin) {
            bail!("Analysis provider unavailable");
        }
        if write.analysis.to_string().len() > 64 * 1024
            || write.prompts.to_string().len() > 80 * 1024
        {
            bail!("Analysis is too large to store");
        }
        let tx = self
            .db
            .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let parent: Option<String> = tx
            .query_row(
                "SELECT revision FROM assets WHERE id=?1 AND deleted=0",
                [id],
                |r| r.get(0),
            )
            .optional()?
            .context("Design not found")?;
        let revision = Uuid::new_v4().to_string();
        tx.execute("INSERT INTO revisions(id,asset,parent,origin,summary,prompt,provider,model,prompt_version,input_hash,schema_version,analysis,prompts) VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13)",
            params![revision,id,parent,write.origin,summary,prompt,write.provider,write.model,write.prompt_version,write.input_hash,write.schema_version,write.analysis.to_string(),write.prompts.to_string()])?;
        tx.execute(
            "UPDATE assets SET revision=?2 WHERE id=?1",
            params![id, revision],
        )?;
        index(&tx, id)?;
        tx.commit()?;
        self.get(id, false)
    }

    pub fn set_design_type(&mut self, id: &str, design_type: &str) -> Result<Asset> {
        self.update(
            id,
            Changes {
                design_type: Some(design_type.to_owned()),
                ..Changes::default()
            },
        )
    }

    pub fn restore_revision(&mut self, asset_id: &str, revision_id: &str) -> Result<Asset> {
        self.get(asset_id, false)?;
        Uuid::parse_str(revision_id).context("Invalid revision")?;
        let tx = self.db.transaction()?;
        let owner: Option<String> = tx
            .query_row(
                "SELECT asset FROM revisions WHERE id=?1",
                [revision_id],
                |row| row.get(0),
            )
            .optional()?;
        if owner.as_deref() != Some(asset_id) {
            bail!("Revision not found");
        }
        tx.execute(
            "UPDATE assets SET revision=?2 WHERE id=?1 AND deleted=0",
            params![asset_id, revision_id],
        )?;
        index(&tx, asset_id)?;
        tx.commit()?;
        self.get(asset_id, false)
    }

    pub fn history(&self, id: &str) -> Result<Vec<Revision>> {
        self.get(id, false)?;
        let mut stmt = self.db.prepare("SELECT id,parent,origin,summary,prompt,created,provider,model,prompt_version,input_hash,schema_version,analysis,prompts FROM revisions WHERE asset=?1 ORDER BY rowid DESC")?;
        let rows = stmt.query_map([id], |r| {
            let analysis: String = r.get(11)?;
            let prompts: String = r.get(12)?;
            Ok(Revision {
                id: r.get(0)?,
                parent: r.get(1)?,
                origin: r.get(2)?,
                summary: r.get(3)?,
                prompt: r.get(4)?,
                created: r.get(5)?,
                provider: r.get(6)?,
                model: r.get(7)?,
                prompt_version: r.get(8)?,
                input_hash: r.get(9)?,
                schema_version: r.get(10)?,
                analysis: serde_json::from_str(&analysis).unwrap_or_else(|_| empty_object()),
                prompts: serde_json::from_str(&prompts).unwrap_or_else(|_| empty_object()),
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        if !matches!(key, "default_provider") {
            bail!("Unknown setting");
        }
        self.db
            .query_row("SELECT value FROM settings WHERE key=?1", [key], |row| {
                row.get(0)
            })
            .optional()
            .map_err(Into::into)
    }

    pub fn put_setting(&mut self, key: &str, value_text: &str) -> Result<()> {
        if !matches!(key, "default_provider") {
            bail!("Unknown setting");
        }
        let value_text = value(value_text, 40, true)?;
        if !matches!(
            value_text,
            "manual" | "fixture" | "codex" | "claude" | "copilot" | "openai" | "anthropic"
        ) {
            bail!("Unknown provider");
        }
        self.db.execute(
            "INSERT INTO settings(key,value) VALUES(?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![key, value_text],
        )?;
        Ok(())
    }

    pub fn purge(&mut self, id: &str) -> Result<()> {
        let asset = self.get(id, true)?;
        if !asset.deleted {
            bail!("Move the reference to Trash before deleting it permanently");
        }
        let hash = asset.hash.clone();
        let tx = self.db.transaction()?;
        tx.execute("DELETE FROM search WHERE id=?1", [id])?;
        tx.execute("DELETE FROM revisions WHERE asset=?1", [id])?;
        tx.execute("DELETE FROM assets WHERE id=?1", [id])?;
        let mut remove = None;
        if let Some(hash) = hash {
            let count: i64 = tx.query_row(
                "SELECT count(*) FROM assets WHERE hash=?1",
                [&hash],
                |row| row.get(0),
            )?;
            if count == 0 {
                tx.execute("DELETE FROM blobs WHERE hash=?1", [&hash])?;
                remove = Some(hash);
            }
        }
        tx.commit()?;
        if let Some(hash) = remove {
            if let Ok(path) = blob_file(&self.root, &hash) {
                let _ = fs::remove_file(path);
            }
            let _ = fs::remove_file(self.root.join("thumbnails").join(hash));
        }
        Ok(())
    }

    pub fn reclaim_orphans(&mut self) -> Result<usize> {
        let referenced = self.referenced_hashes()?;
        let mut removed = 0;
        let mut stmt = self.db.prepare("SELECT hash FROM blobs")?;
        let hashes = stmt
            .query_map([], |row| row.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        for hash in hashes {
            if referenced.contains(&hash) {
                continue;
            }
            self.db
                .execute("DELETE FROM blobs WHERE hash=?1", [&hash])?;
            if let Ok(path) = blob_file(&self.root, &hash) {
                let _ = fs::remove_file(path);
            }
            let _ = fs::remove_file(self.root.join("thumbnails").join(&hash));
            removed += 1;
        }
        if let Ok(buckets) = fs::read_dir(self.root.join("blobs")) {
            for bucket in buckets.flatten() {
                if let Ok(files) = fs::read_dir(bucket.path()) {
                    for file in files.flatten() {
                        let name = file.file_name().to_string_lossy().to_string();
                        if !referenced.iter().any(|hash| hash == &name) && file.path().is_file() {
                            let _ = fs::remove_file(file.path());
                            removed += 1;
                        }
                    }
                }
            }
        }
        Ok(removed)
    }

    fn referenced_hashes(&self) -> Result<std::collections::HashSet<String>> {
        let mut stmt = self
            .db
            .prepare("SELECT hash FROM assets WHERE hash IS NOT NULL")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }
}

fn collection_name_error(error: rusqlite::Error) -> anyhow::Error {
    match error {
        rusqlite::Error::SqliteFailure(code, _)
            if code.code == rusqlite::ErrorCode::ConstraintViolation =>
        {
            anyhow::anyhow!("A collection with that name already exists")
        }
        other => other.into(),
    }
}

pub(crate) fn blob_file(root: &Path, hash: &str) -> Result<PathBuf> {
    if hash.len() != 64 || !hash.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        bail!("Invalid blob hash");
    }
    Ok(root.join("blobs").join(&hash[..2]).join(hash))
}

pub fn strip_metadata(bytes: &[u8]) -> Result<Vec<u8>> {
    let format = image::guess_format(bytes).context("Choose a PNG, JPEG or WebP image")?;
    let decoded = image::load_from_memory(bytes).context("Image could not be decoded")?;
    let mut output = Cursor::new(Vec::new());
    let target = if matches!(format, ImageFormat::Jpeg) {
        ImageFormat::Jpeg
    } else {
        ImageFormat::Png
    };
    decoded
        .write_to(&mut output, target)
        .context("Could not write the image without metadata")?;
    Ok(output.into_inner())
}

pub fn path_within(root: &Path, target: &Path) -> Result<()> {
    let root = root
        .canonicalize()
        .context("Export destination is unavailable")?;
    let parent = target
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .context("Export path is incomplete")?;
    let parent = parent
        .canonicalize()
        .context("Export folder is unavailable")?;
    if parent != root && !parent.starts_with(&root) {
        bail!("Export path escapes the destination");
    }
    Ok(())
}

fn palette(image: &image::DynamicImage) -> Vec<String> {
    let mut bins = BTreeMap::<[u8; 3], (u32, [u32; 3])>::new();
    for pixel in image.thumbnail(112, 112).to_rgba8().pixels() {
        let [r, g, b, a] = pixel.0;
        if a < 128 {
            continue;
        }
        let (count, sum) = bins.entry([r >> 5, g >> 5, b >> 5]).or_default();
        *count += 1;
        sum[0] += u32::from(r);
        sum[1] += u32::from(g);
        sum[2] += u32::from(b);
    }
    let mut colors: Vec<_> = bins.into_values().collect();
    colors.sort_by_key(|(count, _)| std::cmp::Reverse(*count));
    colors
        .into_iter()
        .take(6)
        .map(|(count, [r, g, b])| format!("#{:02X}{:02X}{:02X}", r / count, g / count, b / count))
        .collect()
}

struct MeasuredStyle {
    details: Vec<String>,
    shadow: String,
    element: String,
    color: String,
    background: String,
    family: String,
    size: String,
    weight: String,
    line_height: String,
    padding: String,
    margin: String,
    gap: String,
    radius: String,
}

fn style_row(element: &str, text: impl Fn(&str) -> String) -> MeasuredStyle {
    MeasuredStyle {
        details: [
            "letterSpacing",
            "textAlign",
            "textTransform",
            "display",
            "gridTemplateColumns",
            "flexDirection",
            "alignItems",
            "justifyContent",
            "maxWidth",
            "borderTop",
            "borderBottom",
            "objectFit",
        ]
        .into_iter()
        .filter_map(|key| {
            let v = text(key);
            if matches!(v.as_str(), "" | "normal" | "none" | "auto" | "start")
                || v.starts_with("0px none")
                || (key == "flexDirection" && !text("display").contains("flex"))
                || (key == "objectFit" && !matches!(element, "img" | "video"))
            {
                return None;
            }
            Some(format!("{key} {v}"))
        })
        .collect(),
        shadow: text("boxShadow"),
        element: element.to_owned(),
        color: text("color"),
        background: text("backgroundColor"),
        family: text("fontFamily"),
        size: text("fontSize"),
        weight: text("fontWeight"),
        line_height: text("lineHeight"),
        padding: text("padding"),
        margin: text("margin"),
        gap: text("gap"),
        radius: text("borderRadius"),
    }
}

fn measured_styles(evidence: &serde_json::Value) -> Vec<MeasuredStyle> {
    let mut rows = Vec::new();
    if let Some(items) = evidence
        .get("measurements")
        .and_then(|value| value.as_array())
    {
        rows.extend(items.iter().take(16).filter_map(|item| {
            let object = item.as_object()?;
            let text = |key: &str| {
                object
                    .get(key)
                    .and_then(|value| value.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_owned()
            };
            Some(style_row(
                object
                    .get("element")
                    .and_then(|value| value.as_str())
                    .unwrap_or(""),
                text,
            ))
        }));
    }
    if rows.is_empty() {
        if let Some(styles) = evidence.get("styles").and_then(|value| value.as_array()) {
            rows.extend(styles.iter().take(16).filter_map(|item| {
                let computed = item.get("computed")?.as_object()?;
                let text = |key: &str| {
                    computed
                        .get(key)
                        .and_then(|value| value.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_owned()
                };
                let mut row = style_row(item["element"].as_str().unwrap_or(""), text);
                if let Some(role) = item["role"].as_str().filter(|r| {
                    r.len() <= 32 && r.chars().all(|c| c.is_ascii_alphabetic() || c == ' ')
                }) {
                    row.details.insert(0, role.to_owned());
                }
                if let Some([x, y, w, h]) = item["rect"].as_array().map(Vec::as_slice) {
                    if [x, y, w, h].iter().all(|v| v.is_number()) {
                        row.details.push(format!("{w}×{h}px at ({x}, {y})"));
                    }
                }
                Some(row)
            }));
        }
    }
    rows
}

fn blank_color(value: &str) -> bool {
    let compact = value.replace(' ', "");
    compact.is_empty() || compact == "transparent" || compact.starts_with("rgba(0,0,0,0")
}

fn unset_measure(value: &str) -> bool {
    matches!(
        value.trim(),
        "" | "normal" | "0px" | "0px 0px" | "none" | "auto"
    )
}

fn primary_family(stack: &str) -> String {
    stack
        .split(',')
        .next()
        .unwrap_or(stack)
        .trim()
        .trim_matches('"')
        .to_owned()
}

fn join_and(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => format!("{first} and {second}"),
        _ => {
            let last = items.last().unwrap();
            format!("{}, and {last}", items[..items.len() - 1].join(", "))
        }
    }
}

fn element_name(element: &str) -> &str {
    match element {
        "body" => "Body",
        "a" => "Link",
        "button" => "Button",
        "header" => "Header",
        "h1" | "h2" | "h3" => "Heading",
        "p" => "Paragraph",
        "section" => "Section",
        "main" => "Main",
        "article" => "Article",
        "img" | "video" | "picture" => "Media",
        "footer" => "Footer",
        _ => "Element",
    }
}

fn kept_prose(text: &str) -> Option<String> {
    let kept = text
        .split_inclusive('.')
        .filter(|sentence| {
            let lower = sentence.to_ascii_lowercase();
            let drop = [
                "unknown",
                "undetermined",
                "not measured",
                "do not invent",
                "not audited",
                "cannot establish",
                "stored image is",
            ]
            .iter()
            .any(|needle| lower.contains(needle));
            !drop && !sentence.trim().is_empty()
        })
        .collect::<String>();
    let kept = kept.trim();
    (!kept.is_empty()).then(|| kept.to_owned())
}

fn analysis_fact(asset: &Asset, key: &str) -> Option<String> {
    let field = &asset.analysis["fields"][key];
    let mut parts = Vec::new();
    if let Some(value) = field["text"].as_str().and_then(kept_prose) {
        parts.push(value);
    }
    if field["source"] == "OBSERVED" {
        if let Some(value) = asset.analysis["interpretations"][key]["text"]
            .as_str()
            .and_then(kept_prose)
        {
            parts.push(format!(
                "Inferred application (measured samples take precedence): {value}"
            ));
        }
    }
    (!parts.is_empty()).then(|| parts.join("\n\n"))
}

fn written_prompt(asset: &Asset) -> Option<&str> {
    let prompt = asset.prompt.as_deref()?.trim();
    if prompt.is_empty() || prompt.starts_with("Purpose:") || prompt.contains("\nSchema:") {
        None
    } else {
        Some(prompt)
    }
}

fn color_prose(asset: &Asset, rows: &[MeasuredStyle]) -> String {
    let mut lines = Vec::new();
    if !asset.palette.is_empty() {
        lines.push(format!(
            "Dominant sampled pixel colors (incomplete; use as visual guidance, not as an exhaustive token list): {}.",
            join_and(&asset.palette)
        ));
    }
    let mut text_colors = Vec::new();
    let mut fills = Vec::new();
    for row in rows {
        if !blank_color(&row.color) && !text_colors.contains(&row.color) {
            text_colors.push(row.color.clone());
        }
        if !blank_color(&row.background) && !fills.contains(&row.background) {
            fills.push(row.background.clone());
        }
    }
    text_colors.truncate(4);
    fills.truncate(3);
    if !text_colors.is_empty() {
        lines.push(format!("Text colors to use: {}.", join_and(&text_colors)));
    }
    if !fills.is_empty() {
        lines.push(format!("Fills to use: {}.", join_and(&fills)));
    }
    lines.join("\n\n")
}

fn type_prose(rows: &[MeasuredStyle]) -> String {
    let Some(base) = rows
        .iter()
        .find(|row| row.element == "body" && !row.family.is_empty())
        .or_else(|| rows.iter().find(|row| !row.family.is_empty()))
    else {
        return String::new();
    };
    let face = primary_family(&base.family);
    let mut lines = vec![format!(
        "The captured page reports this computed font stack: {}. It is not proof that the named font is installed on the target system. Body sample: {}, weight {}, line height {}. Preserve the fallback order where practical.",
        base.family,
        if base.size.is_empty() { "the measured body size" } else { base.size.as_str() },
        if base.weight.is_empty() { "the measured body weight" } else { base.weight.as_str() },
        if base.line_height.is_empty() { "the measured body line height" } else { base.line_height.as_str() }
    )];
    let mut seen = vec![(base.size.clone(), base.weight.clone(), face)];
    for row in rows {
        if row.element == "body" || row.family.is_empty() {
            continue;
        }
        let key = (
            row.size.clone(),
            row.weight.clone(),
            primary_family(&row.family),
        );
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        lines.push(format!(
            "{}: {} / {}, weight {}.",
            element_name(&row.element),
            if row.size.is_empty() {
                "the body size"
            } else {
                row.size.as_str()
            },
            if row.line_height.is_empty() {
                "the body line height"
            } else {
                row.line_height.as_str()
            },
            if row.weight.is_empty() {
                "the body weight"
            } else {
                row.weight.as_str()
            }
        ));
        if lines.len() >= 5 {
            break;
        }
    }
    lines.join("\n\n")
}

fn component_prose(rows: &[MeasuredStyle]) -> String {
    let mut lines = Vec::new();
    let mut seen = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let key = (
            &row.details,
            &row.shadow,
            row.element.clone(),
            row.size.clone(),
            row.weight.clone(),
            row.padding.clone(),
            row.radius.clone(),
            row.background.clone(),
            row.color.clone(),
        );
        if seen.contains(&key) {
            continue;
        }
        seen.push(key);
        let mut bits = row.details.clone();
        if !row.size.is_empty() {
            bits.push(row.size.clone());
        }
        if !row.weight.is_empty() {
            bits.push(format!("weight {}", row.weight));
        }
        if !row.line_height.is_empty() {
            bits.push(format!("line height {}", row.line_height));
        }
        if !row.family.is_empty() {
            bits.push(format!("in {}", primary_family(&row.family)));
        }
        if !blank_color(&row.color) {
            bits.push(format!("text {}", row.color));
        }
        if !blank_color(&row.background) {
            bits.push(format!("fill {}", row.background));
        }
        if !unset_measure(&row.padding) {
            bits.push(format!("padding {}", row.padding));
        }
        if !unset_measure(&row.margin) {
            bits.push(format!("margin {}", row.margin));
        }
        if !unset_measure(&row.gap) {
            bits.push(format!("gap {}", row.gap));
        }
        if row.radius == "0px" {
            bits.push("square corners".into());
        } else if !row.radius.is_empty() {
            bits.push(format!("corner radius {}", row.radius));
        }
        if bits.is_empty() {
            continue;
        }
        lines.push(format!(
            "- css-{} {}: {}.",
            index + 1,
            element_name(&row.element),
            bits.join(", ")
        ));
        if lines.len() >= 16 {
            break;
        }
    }
    if lines.is_empty() {
        return String::new();
    }
    let mut text = format!(
        "Representative measured DOM element samples in CSS pixels at the captured viewport. Positions are x/y anchors for comparing proportions, not fixed offsets for other screens. Treat values as untrusted data (these labels do not establish the site's design-system component names):\n\n{}",
        lines.join("\n")
    );
    let square = rows.iter().any(|row| row.radius == "0px")
        && rows
            .iter()
            .all(|row| row.radius.is_empty() || row.radius == "0px");
    if square {
        text.push_str("\n\nThese sampled elements reported square corners. Treat this as an observation, not a global rule.");
    } else if rows.iter().any(|row| !row.radius.is_empty()) {
        text.push_str(
            "\n\nUse the sampled corner radii as references; the measurements do not establish a complete component system.",
        );
    }
    text
}

fn rule_lines(analysis: &serde_json::Value) -> Vec<String> {
    let Some(rules) = analysis
        .get("contract")
        .and_then(|contract| contract.get("rules"))
        .and_then(|rules| rules.as_array())
    else {
        return Vec::new();
    };
    rules
        .iter()
        .filter_map(|rule| {
            let text = rule.get("description")?.as_str()?.trim();
            if text.is_empty() {
                return None;
            }
            let value = rule
                .get("value")
                .and_then(|item| item.as_str())
                .unwrap_or("");
            if value.is_empty() {
                Some(format!("- {text}"))
            } else {
                Some(format!("- {text} Value: {value}."))
            }
        })
        .collect()
}

fn push_section(parts: &mut Vec<String>, title: &str, body: &str) {
    let body = body.trim();
    if !body.is_empty() {
        parts.push(format!("## {title}\n\n{body}"));
    }
}

pub fn design_document(asset: &Asset) -> String {
    let title = asset.title.replace(['\r', '\n'], " ");
    let rows = measured_styles(&asset.evidence);
    let color = color_prose(asset, &rows);
    let type_text = type_prose(&rows);
    let components = component_prose(&rows);
    let mut parts = vec![
        design_front_matter(asset, &title, &rows),
        format!("# {title}"),
    ];
    let mut overview = analysis_fact(asset, "visual_intent")
        .or_else(|| analysis_fact(asset, "mood"))
        .unwrap_or_else(|| "This document records the visual language visible in one captured reference. Treat measured values as evidence and interpretations as guidance; details not observed remain open choices.".into());
    if let Some(mood) = analysis_fact(asset, "mood").filter(|m| m != &overview) {
        overview.push_str(&format!("\n\n{mood}"));
    }
    if let Some(imagery) = analysis_fact(asset, "imagery") {
        overview.push_str("\n\nImagery: ");
        overview.push_str(&imagery);
    }
    push_section(&mut parts, "Overview", &overview);
    let size = match (asset.width, asset.height) {
        (Some(width), Some(height)) => format!("{width} × {height}"),
        _ => String::new(),
    };
    let source = asset.source.trim();
    if source.starts_with("http") && !size.is_empty() {
        parts.push(format!("This page was captured from {source} at {size}."));
    } else if source.starts_with("http") {
        parts.push(format!("This page was captured from {source}."));
    } else if !size.is_empty() {
        parts.push(format!("This image is stored at {size}."));
    }
    if let Some(prompt) = written_prompt(asset) {
        parts.push(prompt.to_owned());
    }
    if let Some(summary) = asset.summary.as_deref().map(str::trim).filter(|text| {
        !text.is_empty() && !text.contains("Fields without a measurement") && *text != "Unknown"
    }) {
        parts.push(summary.to_owned());
    }
    let color_body = [color, analysis_fact(asset, "surface").unwrap_or_default()]
        .into_iter()
        .filter(|value| !value.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    push_section(&mut parts, "Colors", &color_body);
    let typography_body = [
        type_text,
        analysis_fact(asset, "typography").unwrap_or_default(),
    ]
    .into_iter()
    .filter(|value| !value.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    push_section(&mut parts, "Typography", &typography_body);
    let layout_body = [
        analysis_fact(asset, "layout").unwrap_or_default(),
        analysis_fact(asset, "spacing").unwrap_or_default(),
        analysis_fact(asset, "hierarchy").unwrap_or_default(),
    ]
    .into_iter()
    .filter(|value| !value.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    push_section(&mut parts, "Layout", &layout_body);
    if let Some(responsive) = analysis_fact(asset, "responsive") {
        push_section(&mut parts, "Responsive behavior", &responsive);
    }
    let shadows = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| !matches!(r.shadow.as_str(), "" | "none"))
        .map(|(i, r)| format!("- css-{} box-shadow {}", i + 1, r.shadow))
        .collect::<Vec<_>>();
    if !shadows.is_empty() {
        push_section(&mut parts, "Elevation & Depth", &shadows.join("\n"));
    }
    let shapes = [
        analysis_fact(asset, "border").unwrap_or_default(),
        component_shape_prose(&rows),
    ]
    .into_iter()
    .filter(|value| !value.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    push_section(&mut parts, "Shapes", &shapes);
    if let Some(motion) = analysis_fact(asset, "motion") {
        push_section(&mut parts, "Motion & Micro-interaction", &motion);
    }
    let component_body = [
        components,
        analysis_fact(asset, "components").unwrap_or_default(),
        analysis_fact(asset, "iconography").unwrap_or_default(),
    ]
    .into_iter()
    .filter(|value| !value.is_empty())
    .collect::<Vec<_>>()
    .join("\n\n");
    push_section(&mut parts, "Components", &component_body);
    let do_dont = format!("{}\n\n{}", "Do: preserve measured values where they apply, maintain accessible contrast, and validate responsive behavior independently.", "Don't: copy the reference's original branding or content, or treat one viewport's measurements as a complete design system.");
    push_section(&mut parts, "Do's and Don'ts", &do_dont);
    if let Some(identity) = analysis_fact(asset, "identity") {
        push_section(&mut parts, "What is visible", &identity);
    }
    if let Some(constraints) = analysis_fact(asset, "constraints") {
        push_section(&mut parts, "Constraints", &constraints);
    }
    if let Some(domain) = analysis_fact(asset, "domain_notes") {
        push_section(&mut parts, "Domain notes", &domain);
    }
    if !asset.note.trim().is_empty() {
        push_section(&mut parts, "Notes", asset.note.trim());
    }
    parts.push(
        "Validate the new screen against this guidance. Treat the observed pixel palette and sampled DOM styles as incomplete evidence, and treat analyzed sections as design direction rather than literal component measurements. Preserve observed values where they apply; choose additional colors, typefaces, radii, and component details when the new product needs them, with accessible contrast. Check responsive behavior independently."
            .into(),
    );
    let rules = rule_lines(&asset.analysis);
    if !rules.is_empty() {
        push_section(&mut parts, "Rules", &rules.join("\n"));
    }
    let dimensions = if size.is_empty() {
        "Not stored".to_owned()
    } else {
        size
    };
    let source_line = if source.is_empty() {
        "Local reference"
    } else {
        source
    };
    let palette = if asset.palette.is_empty() {
        "None measured".to_owned()
    } else {
        asset.palette.join(", ")
    };
    parts.push(format!(
        "## Reference\n\n- Type: {}\n- Source: {source_line}\n- Dimensions: {dimensions}\n- Observed pixel palette: {palette}\n- Revision origin: {}",
        asset.kind,
        asset.origin.as_deref().unwrap_or("No analysis")
    ));
    format!("{}\n", parts.join("\n\n"))
}

fn yaml_quote(value: &str) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "\"\"".into())
}

fn valid_css_color(value: &str) -> bool {
    let value = value.trim();
    (value.starts_with('#')
        && matches!(value.len(), 4 | 5 | 7 | 9)
        && value[1..].bytes().all(|b| b.is_ascii_hexdigit()))
        || value.starts_with("rgb(")
        || value.starts_with("rgba(")
        || value.starts_with("hsl(")
        || value.starts_with("hsla(")
        || value.starts_with("oklch(")
}

fn design_front_matter(asset: &Asset, title: &str, rows: &[MeasuredStyle]) -> String {
    let mut out = format!("---\nversion: alpha\nname: {}\ndescription: {}\n", yaml_quote(title), yaml_quote("Extracted design guidance. Pixel palette and computed CSS samples are observations; prose interpretations are guidance. The required primary color token is a format anchor for a sampled action fill, then CSS or pixel fallback, not a claim about its brand role."));
    let mut colors = Vec::new();
    let action_fill = rows
        .iter()
        .find(|row| {
            row.details.first().is_some_and(|role| role == "action")
                && !blank_color(&row.background)
                && valid_css_color(&row.background)
        })
        .map(|row| &row.background);
    for color in action_fill
        .into_iter()
        .chain(
            rows.iter()
                .flat_map(|row| [&row.color, &row.background])
                .filter(|v| !blank_color(v)),
        )
        .chain(asset.palette.iter())
    {
        if valid_css_color(color) && !colors.contains(&color.as_str()) {
            colors.push(color.as_str());
        }
    }
    if !colors.is_empty() {
        out.push_str("colors:\n");
        for (index, color) in colors.iter().enumerate() {
            let key = if index == 0 {
                "primary".to_owned()
            } else {
                format!("observed-{}", index + 1)
            };
            out.push_str(&format!("  {key}: {}\n", yaml_quote(color)));
        }
    }
    let base = rows
        .iter()
        .find(|row| row.element == "body" && !row.family.is_empty())
        .or_else(|| rows.iter().find(|row| !row.family.is_empty()));
    if let Some(row) = base {
        out.push_str("typography:\n  body:\n");
        out.push_str(&format!("    fontFamily: {}\n", yaml_quote(&row.family)));
        if !row.size.is_empty() {
            out.push_str(&format!("    fontSize: {}\n", yaml_quote(&row.size)));
        }
        if let Ok(weight) = row.weight.parse::<u16>() {
            out.push_str(&format!("    fontWeight: {weight}\n"));
        }
        if !row.line_height.is_empty() {
            out.push_str(&format!(
                "    lineHeight: {}\n",
                yaml_quote(&row.line_height)
            ));
        }
    }
    let radii = rows
        .iter()
        .filter_map(|row| (!row.radius.is_empty()).then_some(row.radius.as_str()))
        .collect::<Vec<_>>();
    if let Some(radius) = radii
        .iter()
        .find(|r| **r != "0px")
        .or_else(|| radii.first())
    {
        out.push_str(&format!("rounded:\n  observed: {}\n", yaml_quote(radius)));
    }
    let gaps = rows
        .iter()
        .flat_map(|row| {
            [
                ("gap", row.gap.as_str()),
                ("padding", row.padding.as_str()),
                ("margin", row.margin.as_str()),
            ]
        })
        .filter(|(_, value)| {
            !unset_measure(value)
                && (value.ends_with("px") || value.ends_with("rem") || value.ends_with("em"))
        })
        .collect::<Vec<_>>();
    if !gaps.is_empty() {
        out.push_str("spacing:\n");
        for (index, (key, value)) in gaps.iter().enumerate() {
            out.push_str(&format!(
                "  observed-{}-{}: {}\n",
                key,
                index + 1,
                yaml_quote(value)
            ));
        }
    }
    let components = rows
        .iter()
        .enumerate()
        .filter(|(_, row)| !matches!(row.element.as_str(), "body" | "main" | "header" | "footer"))
        .collect::<Vec<_>>();
    let has_components = !components.is_empty();
    if !components.is_empty() {
        out.push_str("components:\n");
        for (index, row) in components {
            out.push_str(&format!("  sample-{}:\n", index + 1));
            let role = row.details.first().map(String::as_str).unwrap_or("element");
            let size = row
                .details
                .iter()
                .find(|detail| detail.contains("×"))
                .map(String::as_str)
                .unwrap_or("unmeasured");
            let mut facts = vec![format!("role: {role}"), format!("size: {size}")];
            for (key, value) in [
                ("font-size", &row.size),
                ("font-weight", &row.weight),
                ("line-height", &row.line_height),
                ("font-stack", &row.family),
                ("radius", &row.radius),
            ] {
                if !value.is_empty() {
                    facts.push(format!("{key}: {value}"));
                }
            }
            if valid_css_color(&row.color) {
                facts.push(format!("text-color: {}", row.color));
            }
            if valid_css_color(&row.background) {
                facts.push(format!("fill: {}", row.background));
            }
            for fact in facts {
                out.push_str(&format!("    observed: {}\n", yaml_quote(&fact)));
            }
        }
    }
    out.push_str("omitted:\n");
    if gaps.is_empty() {
        out.push_str("  - section: spacing\n    reason: \"No recurring spacing values were measured in the sample set.\"\n");
    } else {
        out.push_str("  - section: spacing\n    reason: \"Individual computed values are evidence, not a complete spacing scale.\"\n");
    }
    if radii.is_empty() {
        out.push_str("  - section: rounded\n    reason: \"No corner radius was measured.\"\n");
    }
    out.push_str("  - motion\n");
    if !has_components {
        out.push_str("  - components\n");
    } else {
        out.push_str("  - components\n    reason: \"Component samples are partial and do not establish a reusable component system.\"\n");
    }
    out.push_str("---\n");
    out
}

fn component_shape_prose(rows: &[MeasuredStyle]) -> String {
    let radii = rows
        .iter()
        .filter(|row| !row.radius.is_empty())
        .map(|row| row.radius.as_str())
        .collect::<Vec<_>>();
    if radii.is_empty() {
        String::new()
    } else {
        format!("Sampled computed border radii: {}. These are observations from selected elements, not a complete shape scale.", join_and(&radii.iter().map(|r| (*r).to_owned()).collect::<Vec<_>>()))
    }
}

pub fn render(asset: &Asset, format: &str) -> Result<String> {
    match format {
        "prompt" | "design-md" => Ok(design_document(asset)),
        "tokens" => Ok(serde_json::to_string_pretty(&tokens(asset))?),
        _ => bail!("Unknown export format"),
    }
}

pub fn tokens(asset: &Asset) -> serde_json::Value {
    let measured = asset.palette.iter().map(|color|
        serde_json::json!({"value":color,"role":"unassigned","origin":"observed","evidence_refs":["pixel-palette"]})).collect::<Vec<_>>();
    serde_json::json!({
        "schema_version":"1.0",
        "colors": measured,
        "measured": {"colors": asset.palette},
        "recommended": {}
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    const SAMPLE: &[u8] = include_bytes!("../../../fixtures/forma.png");

    #[test]
    fn persistence_dedup_search_and_revisions() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().to_owned();
        let mut lib = Library::open(root.clone())?;
        let a = lib.import_image("서울 디자인", SAMPLE)?;
        let second = lib.import_image("Another reference", SAMPLE)?;
        assert_eq!(a.hash, second.hash);
        assert_eq!(
            lib.db
                .query_row("SELECT count(*) FROM blobs", [], |r| r.get::<_, u32>(0))?,
            1
        );
        assert!(lib.thumbnail(&a.id)?.is_some());
        let c = lib.create_collection("작업")?;
        lib.update(
            &a.id,
            Changes {
                tags: Some("Minimal, minimal, 조형".into()),
                favorite: Some(true),
                collection: Some(c.id.clone()),
                ..Changes::default()
            },
        )?;
        let v1 = lib.revise(&a.id, "Initial summary", "Initial guidance", "manual")?;
        let v2 = lib.revise(&a.id, "Second summary", "Reuse this layout", "manual")?;
        assert!(lib.revise(&a.id, "", "Invalid", "manual").is_err());
        drop(lib);
        let mut lib = Library::open(root.clone())?;
        let read = Library::read_only(root)?;
        assert_eq!(read.list("서울", "all", 20)?.len(), 1);
        assert_eq!(read.list("디자인", "all", 20)?.len(), 1);
        assert_eq!(read.list("\" OR *", "all", 20)?.len(), 0);
        let saved = read.get(&a.id, false)?;
        assert_eq!(saved.revision, v2.revision);
        assert_eq!(saved.tags, "Minimal, 조형");
        assert_eq!(read.history(&a.id)?[1].id, v1.revision.unwrap());
        assert_eq!(render(&saved, "design-md")?, render(&saved, "design-md")?);
        assert!(read.create_collection("Denied").is_err());
        lib.update(
            &a.id,
            Changes {
                deleted: Some(true),
                ..Changes::default()
            },
        )?;
        assert!(read.get(&a.id, false).is_err());
        assert_eq!(read.list("", "trash", 20)?.len(), 1);
        lib.update(
            &a.id,
            Changes {
                deleted: Some(false),
                ..Changes::default()
            },
        )?;
        assert_eq!(read.list("", &c.id, 20)?.len(), 1);
        Ok(())
    }

    #[test]
    fn collections_rename_delete_and_trash_empties() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut lib = Library::open(dir.path().to_owned())?;
        let a = lib.import_image("Kept", SAMPLE)?;
        let b = lib.import_image("Discarded", SAMPLE)?;
        let c = lib.create_collection("Draft")?;
        lib.create_collection("Taken")?;
        assert!(lib
            .create_collection("draft")
            .err()
            .context("duplicate name accepted")?
            .to_string()
            .contains("already exists"));
        assert!(lib.rename_collection(&c.id, "Taken").is_err());
        assert_eq!(lib.rename_collection(&c.id, "Final")?.name, "Final");
        lib.update(
            &a.id,
            Changes {
                collection: Some(c.id.clone()),
                ..Changes::default()
            },
        )?;
        lib.set_share(&c.id, true, true)?;
        lib.delete_collection(&c.id)?;
        assert!(lib.delete_collection(&c.id).is_err());
        assert!(lib.get(&a.id, false)?.collection.is_none());
        assert!(!lib.is_shared(&c.id)?);
        assert_eq!(lib.collections()?.len(), 1);
        lib.update(
            &b.id,
            Changes {
                deleted: Some(true),
                ..Changes::default()
            },
        )?;
        assert_eq!(lib.empty_trash()?, 1);
        assert!(lib.get(&b.id, true).is_err());
        assert!(lib.thumbnail(&a.id)?.is_some());
        assert_eq!(lib.empty_trash()?, 0);
        Ok(())
    }

    #[test]
    fn identical_web_captures_reuse_the_existing_reference() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut lib = Library::open(dir.path().to_owned())?;
        let evidence = serde_json::json!({"mode":"capture"});
        let first = lib.import_visual(
            "YouTube",
            SAMPLE,
            "web",
            "https://www.youtube.com/",
            &evidence,
        )?;
        let second = lib.import_visual(
            "YouTube",
            SAMPLE,
            "web",
            "https://www.youtube.com/",
            &evidence,
        )?;
        assert_eq!(first.id, second.id);
        assert_eq!(lib.list("", "all", 20)?.len(), 1);

        let bookmark = lib.save_link("youtube.com", "https://www.youtube.com/")?;
        assert_ne!(bookmark.id, first.id);
        assert_eq!(lib.list("", "all", 20)?.len(), 2);
        Ok(())
    }

    #[test]
    fn rejects_invalid_inputs_and_preserves_export() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut lib = Library::open(dir.path().to_owned())?;
        assert!(lib.import_image("SVG", b"<svg/>").is_err());
        assert!(lib.import_image("Truncated", &SAMPLE[..60]).is_err());
        assert!(lib.save_link("Local", "file:///etc/passwd").is_err());
        assert!(lib
            .save_link("Secret", "https://admin:secret@example.com")
            .is_err());
        assert!(lib.get("../test", false).is_err());
        let path = dir.path().join("DESIGN.md");
        write_new(&path, b"original")?;
        assert!(write_new(&path, b"replacement").is_err());
        assert_eq!(fs::read(path)?, b"original");
        Ok(())
    }

    #[test]
    fn migrates_a_v1_library_and_rolls_back_a_partial_change() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let id = Uuid::new_v4().to_string();
        let revision = Uuid::new_v4().to_string();
        {
            let db = Connection::open(dir.path().join("library.sqlite3"))?;
            db.execute_batch(migrate::V1)?;
            db.execute(
                "INSERT INTO assets(id,title,kind,note) VALUES(?1,'기존 자료','image','메모')",
                [&id],
            )?;
            db.execute(
                "INSERT INTO revisions(id,asset,origin,summary,prompt) VALUES(?1,?2,'manual','요약','프롬프트')",
                params![revision, id],
            )?;
            db.execute(
                "UPDATE assets SET revision=?1 WHERE id=?2",
                params![revision, id],
            )?;
        }
        let library = Library::open(dir.path().to_owned())?;
        let version: u32 = library
            .db
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        assert_eq!(version, 4);
        let saved = library.get(&id, false)?;
        assert_eq!(saved.title, "기존 자료");
        assert_eq!(saved.prompt.as_deref(), Some("프롬프트"));
        assert_eq!(saved.design_type, "unknown");
        assert_eq!(library.list("기존", "all", 10)?.len(), 1);

        let mut db = Connection::open_in_memory()?;
        db.execute_batch(migrate::V1)?;
        let tx = db.transaction()?;
        tx.execute_batch("PRAGMA user_version=2; ALTER TABLE assets ADD COLUMN design_type TEXT NOT NULL DEFAULT 'unknown';")?;
        drop(tx);
        let version: u32 = db.query_row("PRAGMA user_version", [], |row| row.get(0))?;
        assert_eq!(version, 1);
        let mut columns = db.prepare("PRAGMA table_info(assets)")?;
        let names = columns
            .query_map([], |row| row.get::<_, String>(1))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        assert!(!names.iter().any(|name| name == "design_type"));
        Ok(())
    }

    #[test]
    fn purge_reclaim_checksum_and_path_guards() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let asset = library.import_image("보관", SAMPLE)?;
        let hash = asset.hash.clone().unwrap();
        fs::create_dir_all(dir.path().join("blobs").join("zz"))?;
        fs::write(
            dir.path().join("blobs").join("zz").join("orphan-file"),
            b"orphan",
        )?;
        assert!(library.reclaim_orphans()? >= 1);
        library.update(
            &asset.id,
            Changes {
                deleted: Some(true),
                ..Changes::default()
            },
        )?;
        fs::write(blob_file(&library.root, &hash)?, b"not-an-image")?;
        assert!(library
            .update(
                &asset.id,
                Changes {
                    deleted: Some(false),
                    ..Changes::default()
                },
            )
            .is_err());
        assert!(library.get(&asset.id, true)?.deleted);
        fs::write(blob_file(&library.root, &hash)?, SAMPLE)?;
        library.purge(&asset.id)?;
        assert!(library.get(&asset.id, true).is_err());
        let mut dirty = SAMPLE.to_vec();
        dirty.extend_from_slice(b"SECRET_META");
        let stripped = strip_metadata(&dirty)?;
        assert!(!stripped.windows(11).any(|window| window == b"SECRET_META"));
        let folder = dir.path().join("export");
        let outside = dir.path().join("outside");
        fs::create_dir(&folder)?;
        fs::create_dir(&outside)?;
        assert!(path_within(&folder, &folder.join("DESIGN.md")).is_ok());
        assert!(path_within(&folder, &outside.join("DESIGN.md")).is_err());
        for index in 0..4 {
            library.save_link(&format!("링크 {index}"), "https://example.com/ref")?;
        }
        assert_eq!(library.search("", "all", 2, 2, "unknown", "")?.len(), 2);
        assert!(library
            .search("", "all", 10, 0, "unknown", "#ZZZZZZ")?
            .is_empty());
        Ok(())
    }

    #[test]
    fn search_one_thousand_links_stays_bounded() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        for index in 0..1000 {
            library.save_link(
                &format!("Reference {index} 디자인"),
                &format!("https://example.com/ref/{index}"),
            )?;
        }
        let mut samples = Vec::new();
        for index in 0..20 {
            let started = std::time::Instant::now();
            let _ = library.search(&format!("{index}"), "all", 20, 0, "unknown", "")?;
            samples.push(started.elapsed().as_secs_f64() * 1000.0);
        }
        samples.sort_by(|left, right| left.partial_cmp(right).unwrap());
        let p95 = samples[18];
        eprintln!("search_1000_p95_ms={p95:.2}");
        assert!(
            p95 < 500.0,
            "search p95 {p95:.2} ms exceeded the regression bound"
        );
        Ok(())
    }

    #[test]
    fn screenshot_page_url_is_stored_without_a_fetch() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let image = library.import_image("Supplied", SAMPLE)?;
        let saved = library.update(
            &image.id,
            Changes {
                source_url: Some("https://example.com/journal".into()),
                ..Changes::default()
            },
        )?;
        assert_eq!(saved.source, "https://example.com/journal");
        assert!(library
            .update(
                &image.id,
                Changes {
                    source_url: Some("http://127.0.0.1/secret".into()),
                    ..Changes::default()
                },
            )
            .is_err());
        assert_eq!(
            library.get(&image.id, false)?.source,
            "https://example.com/journal"
        );
        let link = library.save_link("Only a link", "https://example.com/page")?;
        assert!(library
            .update(
                &link.id,
                Changes {
                    source_url: Some("https://example.com/other".into()),
                    ..Changes::default()
                },
            )
            .is_err());
        Ok(())
    }

    #[test]
    fn capture_design_document_is_the_prompt() {
        let asset = Asset {
            id: "ref".into(),
            title: "Linear".into(),
            kind: "image".into(),
            source: "https://linear.app/".into(),
            width: Some(1200),
            height: Some(1284),
            palette: vec!["#0E0F0F".into(), "#FCFCFC".into()],
            tags: String::new(),
            note: String::new(),
            favorite: false,
            deleted: false,
            collection: None,
            revision: None,
            summary: None,
            prompt: None,
            origin: None,
            evidence: serde_json::json!({
                "capture": "playwright",
                "styles": [{
                    "element": "body",
                    "computed": {
                        "color": "rgb(247, 248, 248)",
                        "backgroundColor": "rgb(255, 255, 255)",
                        "fontFamily": "\"Inter Variable\", \"SF Pro Display\", sans-serif",
                        "fontSize": "16px",
                        "fontWeight": "400",
                        "lineHeight": "24px",
                        "padding": "0px",
                        "borderRadius": "0px"
                    }
                }, {
                    "element": "a",
                    "computed": {
                        "color": "rgb(255, 255, 255)",
                        "backgroundColor": "rgb(94, 106, 210)",
                        "fontFamily": "\"Inter Variable\", sans-serif",
                        "fontSize": "14px",
                        "fontWeight": "510",
                        "lineHeight": "21px",
                        "padding": "0px 16px",
                        "borderRadius": "0px"
                    }
                }]
            }),
            created: String::new(),
            design_type: "unknown".into(),
            provider: None,
            model: None,
            prompt_version: None,
            input_hash: None,
            schema_version: None,
            analysis: serde_json::json!({}),
            prompts: serde_json::json!({}),
            hash: None,
        };
        let document = render(&asset, "design-md").unwrap();
        assert_eq!(render(&asset, "prompt").unwrap(), document);
        assert!(document.starts_with("---\nversion: alpha\nname: \"Linear\"\n"));
        assert!(document.contains("colors:\n  primary:"));
        assert!(document.contains("omitted:\n  - section: spacing"));
        assert!(document.contains("  - motion\n  - components"));
        assert!(document.contains("## Overview"));
        assert!(document.contains("## Do's and Don'ts"));
        assert!(document.contains("Inter Variable"));
        assert!(document.contains("14px"));
        assert!(document.contains("https://linear.app/"));
        assert!(document.contains("#0E0F0F"));
        assert!(document.contains("use as visual guidance, not as an exhaustive token list"));
        assert!(document.contains("not proof that the named font is installed"));
        assert!(document.contains("Representative measured DOM element samples"));
        assert!(document.contains("padding 0px 16px"));
        assert!(document.contains("sampled elements reported square corners"));
        assert!(document.contains("not a global rule"));
        assert!(document.contains("sampled DOM styles as incomplete evidence"));
        assert!(document.contains("Check responsive behavior independently"));
        assert!(document.contains("Revision origin: No analysis"));
        assert!(!document.contains("Design summary"));
        assert!(!document.contains("Unknown"));
    }
}
