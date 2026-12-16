use crate::index;
use anyhow::Result;
use rusqlite::Connection;

pub fn apply(tx: &Connection) -> Result<()> {
    tx.execute_batch(
        "
        DROP VIEW IF EXISTS designs;
        ALTER TABLE assets ADD COLUMN design_type TEXT NOT NULL DEFAULT 'unknown';
        CREATE TABLE revisions_v2(
         id TEXT PRIMARY KEY, asset TEXT NOT NULL REFERENCES assets(id), parent TEXT,
         origin TEXT NOT NULL CHECK(origin IN ('manual','fixture','deterministic','codex','claude','openai','anthropic','copilot','composed')),
         summary TEXT NOT NULL, prompt TEXT NOT NULL,
         provider TEXT, model TEXT, prompt_version TEXT, input_hash TEXT, schema_version TEXT,
         analysis TEXT NOT NULL DEFAULT '{}', prompts TEXT NOT NULL DEFAULT '{}',
         created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
        INSERT INTO revisions_v2(id,asset,parent,origin,summary,prompt,created)
         SELECT id,asset,parent,origin,summary,prompt,created FROM revisions;
        DROP TABLE revisions;
        ALTER TABLE revisions_v2 RENAME TO revisions;
        CREATE TABLE jobs(
         id TEXT PRIMARY KEY, kind TEXT NOT NULL, asset TEXT, status TEXT NOT NULL, stage TEXT NOT NULL,
         detail TEXT NOT NULL DEFAULT '', error TEXT NOT NULL DEFAULT '', payload TEXT NOT NULL DEFAULT '{}',
         created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, updated TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
        CREATE TABLE kits(
         id TEXT PRIMARY KEY, name TEXT NOT NULL, members TEXT NOT NULL, output TEXT NOT NULL,
         created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP, updated TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
        CREATE TABLE settings(key TEXT PRIMARY KEY, value TEXT NOT NULL);
        CREATE VIEW designs AS
        SELECT a.id AS id, a.title AS title, a.kind AS kind, a.source AS source, a.hash AS hash,
         a.width AS width, a.height AS height, a.palette AS palette, a.tags AS tags, a.note AS note,
         a.favorite AS favorite, a.deleted AS deleted, a.collection AS collection, a.revision AS revision,
         a.evidence AS evidence, a.created AS created, a.design_type AS design_type,
         r.summary AS summary, r.prompt AS prompt, r.origin AS origin, r.provider AS provider, r.model AS model,
         r.prompt_version AS prompt_version, r.input_hash AS input_hash, r.schema_version AS schema_version,
         coalesce(r.analysis, '{}') AS analysis, coalesce(r.prompts, '{}') AS prompts
        FROM assets a LEFT JOIN revisions r ON r.id = a.revision;
        PRAGMA user_version=2;
        ",
    )?;
    let mut stmt = tx.prepare("SELECT id FROM assets")?;
    let ids = stmt
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    drop(stmt);
    for id in ids {
        index(tx, &id)?;
    }
    Ok(())
}

pub fn apply_v4(tx: &Connection) -> Result<()> {
    tx.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS preference_events(
         id TEXT PRIMARY KEY,
         reference_id TEXT,
         revision TEXT NOT NULL DEFAULT '',
         event_type TEXT NOT NULL,
         domain TEXT NOT NULL DEFAULT 'global',
         scope TEXT NOT NULL DEFAULT 'global',
         scope_id TEXT NOT NULL DEFAULT '',
         polarity TEXT NOT NULL DEFAULT 'prefer',
         statement TEXT NOT NULL DEFAULT '',
         evidence TEXT NOT NULL DEFAULT '',
         share INTEGER NOT NULL DEFAULT 0,
         excluded INTEGER NOT NULL DEFAULT 0,
         created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
        PRAGMA user_version=4;
        ",
    )?;
    Ok(())
}

pub fn apply_v3(tx: &Connection) -> Result<()> {
    tx.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS shares(
         collection TEXT PRIMARY KEY REFERENCES collections(id),
         shared INTEGER NOT NULL DEFAULT 0,
         preview INTEGER NOT NULL DEFAULT 0);
        PRAGMA user_version=3;
        ",
    )?;
    Ok(())
}

pub const V1: &str = "
CREATE TABLE assets(
 id TEXT PRIMARY KEY, title TEXT NOT NULL, kind TEXT NOT NULL CHECK(kind IN ('image','web')),
 source TEXT NOT NULL DEFAULT '', hash TEXT REFERENCES blobs(hash), width INTEGER, height INTEGER,
 palette TEXT NOT NULL DEFAULT '[]', tags TEXT NOT NULL DEFAULT '', note TEXT NOT NULL DEFAULT '',
 favorite INTEGER NOT NULL DEFAULT 0, deleted INTEGER NOT NULL DEFAULT 0,
 collection TEXT REFERENCES collections(id), revision TEXT, evidence TEXT NOT NULL DEFAULT '{}',
 created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE TABLE blobs(hash TEXT PRIMARY KEY, mime TEXT NOT NULL, bytes INTEGER NOT NULL);
CREATE TABLE collections(id TEXT PRIMARY KEY,name TEXT NOT NULL COLLATE NOCASE UNIQUE);
CREATE TABLE revisions(id TEXT PRIMARY KEY,asset TEXT NOT NULL REFERENCES assets(id),parent TEXT REFERENCES revisions(id),
 origin TEXT NOT NULL CHECK(origin IN ('manual','fixture')),summary TEXT NOT NULL,prompt TEXT NOT NULL,
 created TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP);
CREATE VIRTUAL TABLE search USING fts5(id UNINDEXED, terms, tokenize='trigram');
CREATE VIEW designs AS SELECT a.*, r.summary, r.prompt, r.origin FROM assets a LEFT JOIN revisions r ON r.id=a.revision;
PRAGMA user_version=1;
";
