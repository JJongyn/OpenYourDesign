use crate::Library;
use anyhow::{bail, Context, Result};
use rusqlite::params;
use serde::Serialize;
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Serialize, Clone, Debug)]
pub struct Job {
    pub id: String,
    pub kind: String,
    pub asset: Option<String>,
    pub status: String,
    pub stage: String,
    pub detail: String,
    pub error: String,
    pub payload: Value,
    pub created: String,
    pub updated: String,
}

pub fn interrupt_abandoned(db: &rusqlite::Connection) -> Result<()> {
    db.execute(
        "UPDATE jobs SET status='interrupted', stage='interrupted', detail=?1, updated=CURRENT_TIMESTAMP WHERE kind!='analyze' AND status IN ('queued','capturing','extracting','analyzing','validating')",
        ["The app stopped before this job finished."],
    )?;
    Ok(())
}

pub(crate) fn row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Job> {
    let payload: String = row.get("payload")?;
    Ok(Job {
        id: row.get("id")?,
        kind: row.get("kind")?,
        asset: row.get("asset")?,
        status: row.get("status")?,
        stage: row.get("stage")?,
        detail: row.get("detail")?,
        error: row.get("error")?,
        payload: serde_json::from_str(&payload).unwrap_or_else(|_| json!({})),
        created: row.get("created")?,
        updated: row.get("updated")?,
    })
}

impl Library {
    pub fn enqueue(&mut self, kind: &str, asset: Option<&str>, payload: &Value) -> Result<Job> {
        if !matches!(kind, "capture" | "analyze" | "compose") {
            bail!("Unknown job");
        }
        let id = Uuid::new_v4().to_string();
        self.db.execute(
            "INSERT INTO jobs(id,kind,asset,status,stage,payload) VALUES(?1,?2,?3,'queued','queued',?4)",
            params![id, kind, asset, payload.to_string()],
        )?;
        self.job(&id)
    }

    pub fn jobs(&self) -> Result<Vec<Job>> {
        let mut stmt = self
            .db
            .prepare("SELECT * FROM jobs ORDER BY created DESC, rowid DESC LIMIT 100")?;
        let rows = stmt.query_map([], row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn job(&self, id: &str) -> Result<Job> {
        Uuid::parse_str(id).context("Invalid job")?;
        self.db
            .query_row("SELECT * FROM jobs WHERE id=?1", [id], row)
            .optional_job()
    }

    pub fn mark_job(
        &mut self,
        id: &str,
        status: &str,
        stage: &str,
        detail: &str,
        error: &str,
        asset: Option<&str>,
    ) -> Result<Job> {
        if !matches!(
            status,
            "queued"
                | "capturing"
                | "extracting"
                | "analyzing"
                | "validating"
                | "completed"
                | "waiting_for_approval"
                | "failed"
                | "cancelled"
                | "interrupted"
        ) {
            bail!("Unknown job status");
        }
        self.db.execute(
            "UPDATE jobs SET status=?2, stage=?3, detail=?4, error=?5, asset=coalesce(?6, asset), updated=CURRENT_TIMESTAMP WHERE id=?1",
            params![id, status, stage, detail, error, asset],
        )?;
        self.job(id)
    }

    pub fn request_cancel(&mut self, id: &str) -> Result<Job> {
        let job = self.job(id)?;
        if matches!(job.status.as_str(), "completed" | "failed" | "cancelled") {
            return Ok(job);
        }
        self.mark_job(
            id,
            "cancelled",
            "cancelled",
            "Cancellation was requested.",
            "",
            None,
        )
    }

    pub fn retry_job(&mut self, id: &str) -> Result<Job> {
        let job = self.job(id)?;
        if !matches!(job.status.as_str(), "failed" | "cancelled" | "interrupted") {
            bail!("Only a failed, cancelled, or interrupted job can be retried");
        }
        self.mark_job(&job.id, "queued", "queued", "Retry requested.", "", None)
    }
}

trait OptionalJob {
    fn optional_job(self) -> Result<Job>;
}
impl OptionalJob for rusqlite::Result<Job> {
    fn optional_job(self) -> Result<Job> {
        self.optional()
            .map_err(anyhow::Error::from)?
            .context("Job not found")
    }
}
use rusqlite::OptionalExtension;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abandoned_jobs_are_interrupted_and_can_retry() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().to_owned();
        let mut library = Library::open(root.clone())?;
        let job = library.enqueue("capture", None, &json!({"url":"https://example.com"}))?;
        library.mark_job(&job.id, "capturing", "capturing", "Rendering", "", None)?;
        drop(library);
        let mut library = Library::open(root)?;
        let recovered = library.job(&job.id)?;
        assert_eq!(recovered.status, "interrupted");
        assert_eq!(library.retry_job(&job.id)?.status, "queued");
        assert_eq!(library.request_cancel(&job.id)?.status, "cancelled");
        assert!(library.retry_job(&job.id).is_ok());
        Ok(())
    }
}
