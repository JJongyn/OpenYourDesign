use crate::{blob_file, sha, Asset, Library};
use anyhow::{bail, Context, Result};
use rusqlite::params;
use serde::Serialize;
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

const HOURS: u64 = 72;
const MAX_RESULT: usize = 200_000;
const MAX_IMAGE: usize = 1_500_000;

const FIELDS: &[&str] = &[
    "identity",
    "visual_intent",
    "mood",
    "typography",
    "spacing",
    "layout",
    "hierarchy",
    "components",
    "surface",
    "border",
    "iconography",
    "imagery",
    "motion",
    "responsive",
    "accessibility",
    "constraints",
    "domain_notes",
];

#[derive(Serialize, Clone, Debug)]
pub struct AnalysisTask {
    pub id: String,
    pub reference_id: String,
    pub status: String,
    pub authorized: bool,
    pub source_revision: String,
    pub checksum: String,
    pub expires: String,
    pub created: String,
    pub detail: String,
    pub model: String,
    pub usage: String,
    pub reused: bool,
}

pub struct Submission<'a> {
    pub id: &'a str,
    pub reference_id: &'a str,
    pub source_revision: &'a str,
    pub checksum: &'a str,
    pub result: &'a Value,
    pub model: &'a str,
    pub usage: &'a str,
}

#[derive(Serialize, Clone, Debug)]
pub struct AnalysisReview {
    pub task: AnalysisTask,
    pub observed: Value,
    pub inferred: Value,
    pub existing_rules: Value,
    pub proposals: Value,
    pub conflicts: Value,
    pub model: String,
    pub usage: String,
}

pub fn utc_stamp(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let tod = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    format!(
        "{year:04}-{month:02}-{day:02} {:02}:{:02}:{:02}",
        tod / 3600,
        (tod % 3600) / 60,
        tod % 60
    )
}

pub fn utc_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    utc_stamp(secs)
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { y + 1 } else { y };
    (year as i32, month as u32, day as u32)
}

fn payload_of(job: &crate::jobs::Job) -> Value {
    job.payload.clone()
}

fn task_from(job: &crate::jobs::Job) -> AnalysisTask {
    let payload = payload_of(job);
    AnalysisTask {
        id: job.id.clone(),
        reference_id: payload
            .get("reference_id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        status: job.status.clone(),
        authorized: payload
            .get("authorized")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        source_revision: payload
            .get("source_revision")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        checksum: payload
            .get("input_checksum")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        expires: payload
            .get("expires")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        created: job.created.clone(),
        detail: job.detail.clone(),
        model: payload
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or("UNKNOWN")
            .to_owned(),
        usage: payload
            .get("usage")
            .and_then(Value::as_str)
            .unwrap_or("UNKNOWN")
            .to_owned(),
        reused: payload
            .get("reused")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

fn open_jobs(library: &Library) -> Result<Vec<crate::jobs::Job>> {
    let mut stmt = library.db.prepare(
        "SELECT * FROM jobs WHERE kind='analyze' ORDER BY created DESC, rowid DESC LIMIT 200",
    )?;
    let rows = stmt.query_map([], crate::jobs::row)?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

impl Library {
    pub fn existing_capture(&self, hash: &str, source: &str) -> Result<Option<Asset>> {
        let id: Option<String> = self
            .db
            .query_row(
                "SELECT id FROM assets WHERE hash=?1 AND source=?2 AND deleted=0 ORDER BY created DESC LIMIT 1",
                params![hash, source],
                |row| row.get(0),
            )
            .optional()?;
        id.map(|id| self.get(&id, false)).transpose()
    }

    pub fn prepare_analysis(&mut self, reference_id: &str) -> Result<AnalysisTask> {
        self.prepare_analysis_sized(reference_id, "original")
    }

    pub fn prepare_analysis_sized(
        &mut self,
        reference_id: &str,
        edge: &str,
    ) -> Result<AnalysisTask> {
        let edge = normalize_edge(edge)?;
        Uuid::parse_str(reference_id).context("Invalid reference")?;
        let asset = self.get(reference_id, false)?;
        let checksum = image_checksum(self, &asset)?;
        let mut reusable: Option<String> = None;
        for job in open_jobs(self)? {
            if job.asset.as_deref() != Some(reference_id) {
                continue;
            }
            let task = self.settle(&job.id)?;
            if matches!(
                task.status.as_str(),
                "pending" | "claimed" | "draft_submitted" | "review_required"
            ) {
                return Ok(task);
            }
            let result_revision = job
                .payload
                .get("result_revision")
                .and_then(Value::as_str)
                .unwrap_or("");
            if task.status == "accepted"
                && task.checksum == checksum
                && result_revision == asset.revision.clone().unwrap_or_default()
                && job.payload.get("schema_version").and_then(Value::as_str) == Some("2.0")
                && job.payload.get("analysis_type").and_then(Value::as_str) == Some("design")
                && reusable.is_none()
            {
                reusable = Some(job.id.clone());
            }
        }
        if let Some(id) = reusable {
            let mut payload = self.job(&id)?.payload;
            payload["reused"] = Value::Bool(true);
            self.write_task(
                &id,
                "accepted",
                "Reused the saved analysis for this image, schema, purpose, and revision. No new model call.",
                &payload,
            )?;
            return self.analysis_task(&id);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let payload = json!({
            "reference_id": reference_id,
            "source_revision": asset.revision.clone().unwrap_or_default(),
            "input_checksum": checksum,
            "analysis_type": "design",
            "approved_fields": ["image", "palette", "dimensions", "evidence", "contract"],
            "schema_version": "2.0",
            "expires": utc_stamp(now.saturating_add(HOURS * 3600)),
            "authorized": false,
            "model": "UNKNOWN",
            "usage": "UNKNOWN",
            "delivery_edge": edge,
            "reused": false,
        });
        let id = Uuid::new_v4().to_string();
        self.db.execute(
            "INSERT INTO jobs(id,kind,asset,status,stage,detail,payload) VALUES(?1,'analyze',?2,'pending','pending','Waiting for analysis authorization.',?3)",
            params![id, reference_id, payload.to_string()],
        )?;
        self.analysis_task(&id)
    }

    pub fn prepare_many(&mut self, ids: &[String]) -> Result<Vec<AnalysisTask>> {
        self.prepare_many_sized(ids, "original")
    }

    pub fn prepare_many_sized(&mut self, ids: &[String], edge: &str) -> Result<Vec<AnalysisTask>> {
        if ids.len() > 20 {
            bail!("Prepare at most 20 references at a time");
        }
        let mut tasks = Vec::new();
        for id in ids {
            tasks.push(self.prepare_analysis_sized(id, edge)?);
        }
        Ok(tasks)
    }

    pub fn analysis_tasks(&self) -> Result<Vec<AnalysisTask>> {
        Ok(open_jobs(self)?
            .into_iter()
            .map(|job| task_from(&job))
            .collect())
    }

    pub fn analysis_task(&self, id: &str) -> Result<AnalysisTask> {
        Ok(task_from(&self.job(id)?))
    }

    pub fn authorize_analysis(&mut self, id: &str) -> Result<AnalysisTask> {
        let task = self.settle(id)?;
        if !matches!(task.status.as_str(), "pending" | "claimed") {
            bail!("This task cannot be authorized");
        }
        let mut payload = self.job(id)?.payload;
        payload["authorized"] = Value::Bool(true);
        self.write_task(
            id,
            &task.status,
            "Input and submission are authorized for this task.",
            &payload,
        )?;
        self.analysis_task(id)
    }

    pub fn revoke_analysis(&mut self, id: &str) -> Result<AnalysisTask> {
        let mut payload = self.job(id)?.payload;
        payload["authorized"] = Value::Bool(false);
        self.write_task(
            id,
            "cancelled",
            "Authorization was revoked. Later reads and submissions stop.",
            &payload,
        )?;
        self.analysis_task(id)
    }

    pub fn cancel_analysis(&mut self, id: &str) -> Result<AnalysisTask> {
        let task = self.analysis_task(id)?;
        if matches!(task.status.as_str(), "accepted" | "rejected" | "cancelled") {
            return Ok(task);
        }
        let mut payload = self.job(id)?.payload;
        payload["authorized"] = Value::Bool(false);
        self.write_task(
            id,
            "cancelled",
            "The analysis task was cancelled.",
            &payload,
        )?;
        self.analysis_task(id)
    }

    pub fn reject_analysis(&mut self, id: &str) -> Result<AnalysisTask> {
        let task = self.settle(id)?;
        if task.status != "review_required" && task.status != "draft_submitted" {
            bail!("There is no draft to reject");
        }
        let payload = self.job(id)?.payload;
        self.write_task(
            id,
            "rejected",
            "The draft was rejected. The saved contract was left unchanged.",
            &payload,
        )?;
        self.analysis_task(id)
    }

    pub fn analysis_input(&mut self, id: &str) -> Result<Value> {
        let task = self.require_open(id)?;
        let asset = self.current_asset(&task)?;
        let bytes = image_bytes(self, &asset)?;
        if bytes.len() > MAX_IMAGE {
            bail!("This image exceeds the analysis delivery limit");
        }
        if sha(&bytes) != task.checksum {
            bail!("Image checksum does not match the task");
        }
        let mut payload = self.job(id)?.payload;
        let edge = payload
            .get("delivery_edge")
            .and_then(Value::as_str)
            .unwrap_or("original")
            .to_owned();
        let (delivered, delivered_width, delivered_height) = deliver_image(&bytes, &edge)?;
        if delivered.len() > MAX_IMAGE {
            bail!("The analysis image exceeds the delivery limit. Choose a smaller analysis size.");
        }
        let delivered_checksum = crate::sha(&delivered);
        payload["authorized"] = Value::Bool(true);
        payload["delivered_checksum"] = json!(delivered_checksum);
        payload["delivered_bytes"] = json!(delivered.len());
        payload["delivered_width"] = json!(delivered_width);
        payload["delivered_height"] = json!(delivered_height);
        let status = if task.status == "pending" {
            "claimed"
        } else {
            task.status.as_str()
        };
        self.write_task(id, status, "An agent claimed this task.", &payload)?;
        let observed = json!({
            "width": asset.width,
            "height": asset.height,
            "palette": asset.palette,
            "evidence": evidence_only(&asset),
        });
        Ok(json!({
            "task_id": task.id,
            "reference_id": task.reference_id,
            "source_revision": task.source_revision,
            "input_checksum": task.checksum,
            "mime": "image/png",
            "image_base64": crate::providers::base64_encode(&delivered),
            "observed": observed,
            "contract": asset.analysis.get("contract").cloned().unwrap_or(json!({"rules":[]})),
            "delivery": "mcp-image",
            "delivery_edge": edge,
            "delivered_checksum": delivered_checksum,
            "delivered_bytes": delivered.len(),
            "delivered_width": delivered_width,
            "delivered_height": delivered_height,
        }))
    }

    pub fn submit_analysis(&mut self, submission: &Submission) -> Result<AnalysisTask> {
        let task = self.require_open(submission.id)?;
        if submission.reference_id != task.reference_id
            || submission.source_revision != task.source_revision
            || submission.checksum != task.checksum
        {
            bail!("Submission does not match this task");
        }
        if matches!(
            task.status.as_str(),
            "review_required" | "draft_submitted" | "accepted"
        ) {
            bail!("A draft was already submitted for this task");
        }
        let asset = self.current_asset(&task)?;
        let bytes = image_bytes(self, &asset)?;
        if sha(&bytes) != submission.checksum {
            bail!("Image checksum does not match the task");
        }
        let text = serde_json::to_string(&submission.result)?;
        if text.len() > MAX_RESULT {
            bail!("Analysis result exceeds the size limit");
        }
        validate_result(submission.result)?;
        let conflicts = conflicts_with(&asset, submission.result);
        let mut payload = self.job(submission.id)?.payload;
        payload["draft"] = submission.result.clone();
        payload["conflicts"] = conflicts;
        payload["model"] = json!(label(submission.model));
        payload["usage"] = json!(label(submission.usage));
        payload["draft_id"] = json!(Uuid::new_v4().to_string());
        let changed = self.db.execute(
            "UPDATE jobs SET status='review_required', stage='review_required', detail=?2, payload=?3, updated=CURRENT_TIMESTAMP WHERE id=?1 AND status IN ('pending','claimed')",
            params![submission.id, "Draft submitted. Review it before saving a revision.", payload.to_string()],
        )?;
        if changed != 1 {
            bail!("A draft was already submitted for this task");
        }
        self.analysis_task(submission.id)
    }

    pub fn analysis_review(&self, id: &str) -> Result<AnalysisReview> {
        let job = self.job(id)?;
        let task = task_from(&job);
        let draft = job.payload.get("draft").cloned().unwrap_or(json!({}));
        let asset = self.get(&task.reference_id, false)?;
        Ok(AnalysisReview {
            observed: json!({
                "width": asset.width,
                "height": asset.height,
                "palette": asset.palette,
            }),
            inferred: draft.get("fields").cloned().unwrap_or(json!({})),
            existing_rules: asset
                .analysis
                .get("contract")
                .cloned()
                .unwrap_or(json!({"rules":[]})),
            proposals: draft.get("proposals").cloned().unwrap_or(json!([])),
            conflicts: job.payload.get("conflicts").cloned().unwrap_or(json!([])),
            model: task.model.clone(),
            usage: task.usage.clone(),
            task,
        })
    }

    pub fn accept_analysis(&mut self, id: &str, selected: &[String]) -> Result<Asset> {
        let task = self.settle(id)?;
        if task.status != "review_required" && task.status != "draft_submitted" {
            bail!("There is no draft to accept");
        }
        let job = self.job(id)?;
        let draft = job
            .payload
            .get("draft")
            .cloned()
            .context("Draft is missing")?;
        let before = self.get(&task.reference_id, false)?;
        let revision_before = before.revision.clone();
        let document = serde_json::to_string(&draft)?;
        let saved = crate::intelligence::import_model_json(
            self,
            &task.reference_id,
            &document,
            crate::intelligence::ImportedRun {
                model: job
                    .payload
                    .get("model")
                    .and_then(Value::as_str)
                    .unwrap_or("UNKNOWN"),
                duration: "UNKNOWN",
                usage: job
                    .payload
                    .get("usage")
                    .and_then(Value::as_str)
                    .unwrap_or("UNKNOWN"),
            },
        )?;
        if saved.revision == revision_before {
            bail!("The draft did not create a revision");
        }
        let current = self.get(&task.reference_id, false)?;
        let merged = merged_rules(&current, &draft, selected);
        let saved = if merged.is_empty() {
            current
        } else {
            crate::intelligence::save_contract(self, &task.reference_id, &merged)?
        };
        let mut payload = self.job(id)?.payload;
        payload["result_revision"] = json!(saved.revision.clone().unwrap_or_default());
        self.write_task(
            id,
            "accepted",
            "The draft was accepted and saved as a revision.",
            &payload,
        )?;
        let statements = draft
            .get("proposals")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .filter(|proposal| {
                selected
                    .iter()
                    .any(|item| proposal.get("id").and_then(Value::as_str) == Some(item))
            })
            .filter_map(|proposal| {
                proposal
                    .get("description")
                    .and_then(Value::as_str)
                    .map(str::to_owned)
            })
            .collect::<Vec<_>>();
        let _ = self.note_accepted_rules(&saved, &statements);
        Ok(saved)
    }

    fn require_open(&mut self, id: &str) -> Result<AnalysisTask> {
        let task = self.settle(id)?;
        if !task.authorized {
            bail!("Analysis authorization is off for this task");
        }
        if !matches!(task.status.as_str(), "pending" | "claimed") {
            bail!("This task is not open");
        }
        Ok(task)
    }

    fn settle(&mut self, id: &str) -> Result<AnalysisTask> {
        let task = self.analysis_task(id)?;
        if matches!(
            task.status.as_str(),
            "accepted" | "rejected" | "cancelled" | "failed" | "expired"
        ) {
            return Ok(task);
        }
        if !task.expires.is_empty() && task.expires.as_str() < utc_now().as_str() {
            let payload = self.job(id)?.payload;
            self.write_task(id, "expired", "The analysis task expired.", &payload)?;
        }
        self.analysis_task(id)
    }

    fn current_asset(&self, task: &AnalysisTask) -> Result<Asset> {
        let asset = self.get(&task.reference_id, false)?;
        let revision = asset.revision.clone().unwrap_or_default();
        if revision != task.source_revision {
            bail!("The reference changed after this task was created");
        }
        Ok(asset)
    }

    fn write_task(&mut self, id: &str, status: &str, detail: &str, payload: &Value) -> Result<()> {
        if !matches!(
            status,
            "pending"
                | "claimed"
                | "draft_submitted"
                | "review_required"
                | "accepted"
                | "rejected"
                | "cancelled"
                | "expired"
                | "failed"
        ) {
            bail!("Unknown analysis status");
        }
        self.db.execute(
            "UPDATE jobs SET status=?2, stage=?2, detail=?3, payload=?4, updated=CURRENT_TIMESTAMP WHERE id=?1",
            params![id, status, detail, payload.to_string()],
        )?;
        Ok(())
    }
}

fn normalize_edge(edge: &str) -> Result<&str> {
    match edge {
        "768" | "1024" | "1280" | "original" => Ok(edge),
        _ => bail!("Analysis image size must be 768, 1024, 1280, or original"),
    }
}

fn deliver_image(bytes: &[u8], edge: &str) -> Result<(Vec<u8>, u32, u32)> {
    let image = image::load_from_memory(bytes).context("Image could not be decoded")?;
    if edge == "original" {
        return Ok((bytes.to_vec(), image.width(), image.height()));
    }
    let max: u32 = edge.parse().unwrap_or(0);
    if image.width().max(image.height()) <= max {
        return Ok((bytes.to_vec(), image.width(), image.height()));
    }
    let scaled = image.thumbnail(max, max);
    let mut png = Vec::new();
    scaled
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .context("Analysis image could not be encoded")?;
    Ok((png, scaled.width(), scaled.height()))
}

fn image_checksum(library: &Library, asset: &Asset) -> Result<String> {
    Ok(sha(&image_bytes(library, asset)?))
}

fn image_bytes(library: &Library, asset: &Asset) -> Result<Vec<u8>> {
    let hash = asset
        .hash
        .as_deref()
        .context("This reference has no image")?;
    let path = blob_file(&library.root, hash)?;
    let bytes = std::fs::read(path)?;
    image::load_from_memory(&bytes).context("Image could not be decoded")?;
    Ok(bytes)
}

fn evidence_only(asset: &Asset) -> Value {
    let measurements = asset
        .evidence
        .get("measurements")
        .cloned()
        .unwrap_or(json!([]));
    json!({
        "capture": asset.evidence.get("capture").and_then(Value::as_str).unwrap_or(""),
        "measurements": measurements,
    })
}

fn label(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        "UNKNOWN".to_owned()
    } else {
        value.chars().take(80).collect()
    }
}

fn validate_result(result: &Value) -> Result<()> {
    let object = result
        .as_object()
        .context("Analysis result must be an object")?;
    if object.get("schema_version").and_then(Value::as_str) != Some("2.0") {
        bail!("schema_version must be 2.0");
    }
    let design_type = object
        .get("design_type")
        .and_then(Value::as_str)
        .unwrap_or("");
    if !matches!(
        design_type,
        "website"
            | "photography"
            | "illustration"
            | "branding"
            | "editorial"
            | "presentation"
            | "unknown"
    ) {
        bail!("Unknown design type");
    }
    let fields = object
        .get("fields")
        .and_then(Value::as_object)
        .context("fields are required")?;
    if fields.len() != FIELDS.len() {
        bail!("Analysis fields do not match the schema");
    }
    for name in FIELDS {
        let field = fields
            .get(*name)
            .and_then(Value::as_object)
            .context("Missing analysis field")?;
        let source = field.get("source").and_then(Value::as_str).unwrap_or("");
        if !matches!(source, "INFERRED" | "UNKNOWN") {
            bail!("Model fields must be INFERRED or UNKNOWN");
        }
        let text = field.get("text").and_then(Value::as_str).unwrap_or("");
        if text.chars().count() > 2000 || text.contains('\0') {
            bail!("Field text is too long");
        }
    }
    let colors = object
        .get("colors")
        .and_then(Value::as_array)
        .context("colors are required")?;
    if colors.len() > 32 {
        bail!("Too many colors");
    }
    for color in colors {
        let source = color.get("source").and_then(Value::as_str).unwrap_or("");
        if !matches!(source, "INFERRED" | "UNKNOWN") {
            bail!("Color roles from a model must be INFERRED or UNKNOWN");
        }
    }
    if let Some(proposals) = object.get("proposals") {
        let proposals = proposals.as_array().context("proposals must be a list")?;
        if proposals.len() > 40 {
            bail!("Too many proposals");
        }
        for proposal in proposals {
            let category = proposal
                .get("category")
                .and_then(Value::as_str)
                .unwrap_or("");
            if !matches!(category, "flexible" | "negative" | "unknown") {
                bail!("An agent cannot submit a locked rule");
            }
            let description = proposal
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("");
            if description.trim().is_empty() || description.chars().count() > 400 {
                bail!("Proposal text is empty or too long");
            }
        }
    }
    Ok(())
}

fn conflicts_with(asset: &Asset, result: &Value) -> Value {
    let locked: Vec<Value> = asset
        .analysis
        .get("contract")
        .and_then(|c| c.get("rules"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|rule| rule.get("category").and_then(Value::as_str) == Some("locked"))
        .collect();
    let mut conflicts = Vec::new();
    for proposal in result
        .get("proposals")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let id = proposal.get("id").and_then(Value::as_str).unwrap_or("");
        let value = proposal.get("value").and_then(Value::as_str).unwrap_or("");
        for rule in &locked {
            let same_id = rule.get("id").and_then(Value::as_str) == Some(id) && !id.is_empty();
            let same_value = !value.is_empty()
                && rule.get("value").and_then(Value::as_str) == Some(value)
                && rule.get("description").and_then(Value::as_str)
                    != proposal.get("description").and_then(Value::as_str);
            if same_id || same_value {
                conflicts.push(json!({
                    "proposal_id": id,
                    "locked_id": rule.get("id").and_then(Value::as_str).unwrap_or(""),
                    "reason": "This proposal conflicts with a locked rule. The locked rule stays until you edit it.",
                }));
            }
        }
    }
    Value::Array(conflicts)
}

fn merged_rules(asset: &Asset, draft: &Value, selected: &[String]) -> Vec<Value> {
    let mut rules = asset
        .analysis
        .get("contract")
        .and_then(|c| c.get("rules"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let locked_ids: Vec<String> = rules
        .iter()
        .filter(|rule| rule.get("category").and_then(Value::as_str) == Some("locked"))
        .filter_map(|rule| rule.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect();
    let conflict_ids: Vec<String> = conflicts_with(asset, draft)
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|item| {
            item.get("proposal_id")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .collect();
    for proposal in draft
        .get("proposals")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let id = proposal.get("id").and_then(Value::as_str).unwrap_or("");
        if id.is_empty() || !selected.iter().any(|item| item == id) {
            continue;
        }
        if locked_ids.iter().any(|locked| locked == id)
            || conflict_ids.iter().any(|item| item == id)
        {
            continue;
        }
        rules.push(json!({
            "id": id,
            "category": proposal.get("category").and_then(Value::as_str).unwrap_or("unknown"),
            "description": proposal.get("description").and_then(Value::as_str).unwrap_or(""),
            "value": proposal.get("value").and_then(Value::as_str).unwrap_or(""),
        }));
    }
    rules
}

use rusqlite::OptionalExtension;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample(library: &mut Library) -> Asset {
        library
            .import_image("Forma", include_bytes!("../../../fixtures/forma.png"))
            .unwrap()
    }

    fn draft() -> Value {
        let mut fields = serde_json::Map::new();
        for name in FIELDS {
            fields.insert(
                (*name).to_owned(),
                json!({"source":"INFERRED","text": format!("{name} from the image")}),
            );
        }
        json!({
            "schema_version": "2.0",
            "design_type": "editorial",
            "fields": fields,
            "colors": [{"value":"#E7E5DC","role":"paper","source":"INFERRED"}],
            "proposals": [{
                "id": "no-drawings",
                "category": "negative",
                "description": "Do not add decorative illustrations",
                "value": ""
            }]
        })
    }

    #[test]
    fn authorization_expiry_and_restart_hold() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path().to_owned();
        let mut library = Library::open(root.clone())?;
        let asset = sample(&mut library);
        let task = library.prepare_analysis(&asset.id)?;
        assert!(library.analysis_input(&task.id).is_err());
        library.authorize_analysis(&task.id)?;
        assert_eq!(library.analysis_input(&task.id)?["delivery"], "mcp-image");
        assert_eq!(library.analysis_task(&task.id)?.status, "claimed");
        drop(library);
        let library = Library::open(root.clone())?;
        assert_eq!(library.analysis_task(&task.id)?.status, "claimed");
        let mut library = library;
        let mut payload = library.job(&task.id)?.payload;
        payload["expires"] = json!("2000-01-01 00:00:00");
        library.write_task(&task.id, "claimed", "test", &payload)?;
        let expired = library.settle(&task.id)?;
        assert_eq!(expired.status, "expired");
        assert!(library.analysis_input(&task.id).is_err());
        Ok(())
    }

    #[test]
    fn submission_guards_and_locked_rules() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let asset = sample(&mut library);
        let saved = crate::intelligence::save_contract(
            &mut library,
            &asset.id,
            &[
                json!({"id":"paper","category":"locked","description":"Keep the paper field","value":"#E7E5DC"}),
            ],
        )?;
        let task = library.prepare_analysis(&saved.id)?;
        library.authorize_analysis(&task.id)?;
        let mut bad = draft();
        bad["fields"]["identity"]["source"] = json!("OBSERVED");
        let revision = saved.revision.clone().unwrap_or_default();
        assert!(library
            .submit_analysis(&Submission {
                id: &task.id,
                reference_id: &saved.id,
                source_revision: &revision,
                checksum: &task.checksum,
                result: &bad,
                model: "",
                usage: "",
            })
            .is_err());
        let mut conflicting = draft();
        conflicting["proposals"] = json!([{
            "id":"paper","category":"flexible","description":"Change the paper field","value":"#E7E5DC"
        }]);
        let task = library.analysis_task(&task.id)?;
        let submitted = library.submit_analysis(&Submission {
            id: &task.id,
            reference_id: &saved.id,
            source_revision: &revision,
            checksum: &task.checksum,
            result: &conflicting,
            model: "gpt-test",
            usage: "",
        })?;
        assert_eq!(submitted.status, "review_required");
        assert!(library
            .submit_analysis(&Submission {
                id: &task.id,
                reference_id: &saved.id,
                source_revision: &revision,
                checksum: &task.checksum,
                result: &conflicting,
                model: "",
                usage: "",
            })
            .is_err());
        let review = library.analysis_review(&task.id)?;
        assert!(!review.conflicts.as_array().unwrap().is_empty());
        let accepted = library.accept_analysis(&task.id, &["paper".into()])?;
        let locked = accepted.analysis["contract"]["rules"]
            .as_array()
            .unwrap()
            .iter()
            .find(|rule| rule["id"] == "paper")
            .unwrap();
        assert_eq!(locked["description"], "Keep the paper field");
        assert_eq!(locked["category"], "locked");
        let again = library.prepare_analysis(&accepted.id)?;
        assert!(again.reused);
        assert_eq!(again.status, "accepted");
        drop(library);
        Ok(())
    }

    #[test]
    fn cancelled_revoked_and_stale_tasks_reject_input() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let asset = sample(&mut library);
        let task = library.prepare_analysis(&asset.id)?;
        library.authorize_analysis(&task.id)?;
        library.revoke_analysis(&task.id)?;
        assert!(library.analysis_input(&task.id).is_err());
        let task = library.prepare_analysis(&asset.id)?;
        library.authorize_analysis(&task.id)?;
        library.cancel_analysis(&task.id)?;
        assert!(library.analysis_input(&task.id).is_err());
        let task = library.prepare_analysis(&asset.id)?;
        library.authorize_analysis(&task.id)?;
        crate::intelligence::save_contract(
            &mut library,
            &asset.id,
            &[
                json!({"id":"ink","category":"locked","description":"Keep the ink","value":"#111111"}),
            ],
        )?;
        assert!(library.analysis_input(&task.id).is_err());
        Ok(())
    }

    #[test]
    fn smaller_delivery_records_a_different_hash() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let asset =
            library.import_image("Editorial", include_bytes!("../../../fixtures/forma.png"))?;
        let task = library.prepare_analysis_sized(&asset.id, "768")?;
        library.authorize_analysis(&task.id)?;
        let input = library.analysis_input(&task.id)?;
        let original = input["input_checksum"].as_str().unwrap_or("");
        let delivered = input["delivered_checksum"].as_str().unwrap_or("");
        assert_ne!(original, delivered);
        assert!(input["delivered_width"].as_u64().unwrap_or(9999) <= 768);
        assert!(input["delivered_height"].as_u64().unwrap_or(9999) <= 768);
        assert!(input["delivered_bytes"].as_u64().unwrap_or(0) > 0);
        let again = library.prepare_analysis_sized(&asset.id, "original")?;
        assert!(!again.reused);
        Ok(())
    }
}
