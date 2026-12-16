use crate::{Asset, Library};
use anyhow::{bail, Result};
use rusqlite::params;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Serialize, Clone, Debug)]
pub struct StyleItem {
    pub statement: String,
    pub polarity: String,
    pub domain: String,
    pub scope: String,
    pub count: u32,
    pub evidence: String,
    pub references: Vec<String>,
}

struct EventWrite<'a> {
    id: &'a str,
    reference_id: &'a str,
    revision: &'a str,
    event_type: &'a str,
    domain: &'a str,
    scope: &'a str,
    scope_id: &'a str,
    polarity: &'a str,
    statement: &'a str,
    evidence: &'a str,
    share: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct PreferenceRecord {
    pub id: String,
    pub domain: String,
    pub scope: String,
    pub polarity: String,
    pub statement: String,
    pub evidence: String,
    pub share: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct StyleProfile {
    pub domain: String,
    pub scope: String,
    pub shared_only: bool,
    pub sharing: String,
    pub preferred: Vec<StyleItem>,
    pub negative: Vec<StyleItem>,
    pub interest: Vec<StyleItem>,
    pub insufficient: Vec<String>,
    pub references: Vec<String>,
}

#[derive(Clone)]
struct Event {
    reference_id: String,
    domain: String,
    scope: String,
    polarity: String,
    statement: String,
    evidence: String,
    share: bool,
}

impl Library {
    pub fn style_shared(&self) -> Result<bool> {
        Ok(self
            .db
            .query_row(
                "SELECT value FROM settings WHERE key='style_shared'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap_or_else(|_| "0".into())
            == "1")
    }

    pub fn set_style_shared(&mut self, enabled: bool) -> Result<()> {
        self.db.execute(
            "INSERT INTO settings(key,value) VALUES('style_shared',?1) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
            params![if enabled { "1" } else { "0" }],
        )?;
        Ok(())
    }

    pub fn add_preference(
        &mut self,
        domain: &str,
        scope: &str,
        polarity: &str,
        statement: &str,
        reference_id: Option<&str>,
        share: bool,
    ) -> Result<String> {
        let domain = domain_name(domain)?;
        let scope = scope_name(scope)?;
        let polarity = polarity_name(polarity)?;
        let statement = clean_statement(statement)?;
        let id = Uuid::new_v4().to_string();
        let event_type = if polarity == "avoid" {
            "explicit_dislike"
        } else {
            "explicit_preference"
        };
        self.insert_event(EventWrite {
            id: &id,
            reference_id: reference_id.unwrap_or(""),
            revision: "",
            event_type,
            domain,
            scope,
            scope_id: "",
            polarity,
            statement: &statement,
            evidence: "explicit",
            share,
        })?;
        Ok(id)
    }

    pub fn update_preference(
        &mut self,
        id: &str,
        domain: &str,
        scope: &str,
        polarity: &str,
        statement: &str,
        share: bool,
    ) -> Result<()> {
        let domain = domain_name(domain)?;
        let scope = scope_name(scope)?;
        let polarity = polarity_name(polarity)?;
        let statement = clean_statement(statement)?;
        let changed = self.db.execute(
            "UPDATE preference_events
             SET domain=?2, scope=?3, polarity=?4, statement=?5, share=?6, evidence='explicit'
             WHERE id=?1 AND excluded=0",
            params![
                id,
                domain,
                scope,
                polarity,
                statement,
                if share { 1 } else { 0 }
            ],
        )?;
        if changed != 1 {
            bail!("Preference not found");
        }
        Ok(())
    }

    pub fn preferences(&self, domain: &str, scope: &str) -> Result<Vec<PreferenceRecord>> {
        let domain = domain_name(domain).unwrap_or("global");
        let scope = scope_name(scope).unwrap_or("global");
        let mut stmt = self.db.prepare(
            "SELECT id, domain, scope, polarity, statement, evidence, share
             FROM preference_events WHERE excluded=0 ORDER BY created",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(PreferenceRecord {
                id: row.get(0)?,
                domain: row.get(1)?,
                scope: row.get(2)?,
                polarity: row.get(3)?,
                statement: row.get(4)?,
                evidence: row.get(5)?,
                share: row.get::<_, i64>(6)? == 1,
            })
        })?;
        let mut records = Vec::new();
        for record in rows {
            let record = record?;
            if domain_matches(domain, &record.domain) && scope_matches(scope, &record.scope) {
                records.push(record);
            }
        }
        Ok(records)
    }

    pub fn remove_preference(&mut self, id: &str) -> Result<()> {
        let changed = self
            .db
            .execute("DELETE FROM preference_events WHERE id=?1", [id])?;
        if changed != 1 {
            bail!("Preference not found");
        }
        Ok(())
    }

    pub fn record_feedback(&mut self, reference_id: &str, kind: &str) -> Result<String> {
        let asset = self.get(reference_id, false)?;
        let (event_type, polarity, statement) = match kind {
            "like" => ("feedback", "prefer", "Like this design"),
            "layout" => ("feedback", "prefer", "Prefer this layout"),
            "colors" => ("feedback", "prefer", "Prefer these colors"),
            "avoid-decoration" => ("feedback", "avoid", "Avoid this decoration"),
            "too-dense" => ("feedback", "avoid", "Too dense"),
            "too-generic" => ("feedback", "avoid", "Too generic"),
            "use-again" => ("reference_reused", "prefer", "Use this style again"),
            _ => bail!("Unknown feedback"),
        };
        let id = Uuid::new_v4().to_string();
        self.insert_event(EventWrite {
            id: &id,
            reference_id: &asset.id,
            revision: asset.revision.as_deref().unwrap_or(""),
            event_type,
            domain: domain_of(&asset),
            scope: "domain",
            scope_id: "",
            polarity,
            statement,
            evidence: "explicit",
            share: false,
        })?;
        Ok(id)
    }

    pub fn note_favorite(&mut self, asset: &Asset, added: bool) -> Result<()> {
        let id = Uuid::new_v4().to_string();
        self.insert_event(EventWrite {
            id: &id,
            reference_id: &asset.id,
            revision: asset.revision.as_deref().unwrap_or(""),
            event_type: if added {
                "favorite_added"
            } else {
                "favorite_removed"
            },
            domain: domain_of(asset),
            scope: "domain",
            scope_id: "",
            polarity: "interest",
            statement: &asset.title,
            evidence: "favorite",
            share: false,
        })
    }

    pub fn note_accepted_rules(&mut self, asset: &Asset, statements: &[String]) -> Result<()> {
        for statement in statements {
            let id = Uuid::new_v4().to_string();
            self.insert_event(EventWrite {
                id: &id,
                reference_id: &asset.id,
                revision: asset.revision.as_deref().unwrap_or(""),
                event_type: "rule_accepted",
                domain: domain_of(asset),
                scope: "collection",
                scope_id: asset.collection.as_deref().unwrap_or(""),
                polarity: "flexible",
                statement,
                evidence: "accepted",
                share: false,
            })?;
        }
        Ok(())
    }

    pub fn style_profile(
        &self,
        domain: &str,
        scope: &str,
        shared_only: bool,
    ) -> Result<StyleProfile> {
        let domain = domain_name(domain).unwrap_or("global");
        let scope = scope_name(scope).unwrap_or("global");
        let sharing_on = self.style_shared()?;
        if shared_only && !sharing_on {
            return Ok(StyleProfile {
                domain: domain.to_owned(),
                scope: scope.to_owned(),
                shared_only: true,
                sharing: "off".into(),
                preferred: Vec::new(),
                negative: Vec::new(),
                interest: Vec::new(),
                insufficient: vec!["Personal style sharing is off.".into()],
                references: Vec::new(),
            });
        }
        let events = self.events()?;
        let mut preferred = Vec::new();
        let mut negative = Vec::new();
        let mut interest = Vec::new();
        let mut references = Vec::new();
        for event in events {
            if !domain_matches(domain, &event.domain) || !scope_matches(scope, &event.scope) {
                continue;
            }
            if shared_only && !self.event_is_shareable(&event)? {
                continue;
            }
            if !event.reference_id.is_empty() && !references.contains(&event.reference_id) {
                references.push(event.reference_id.clone());
            }
            let item = StyleItem {
                statement: event.statement.clone(),
                polarity: event.polarity.clone(),
                domain: event.domain.clone(),
                scope: event.scope.clone(),
                count: 1,
                evidence: event.evidence.clone(),
                references: if event.reference_id.is_empty() {
                    Vec::new()
                } else {
                    vec![event.reference_id.clone()]
                },
            };
            match event.polarity.as_str() {
                "avoid" => push_count(&mut negative, item),
                "interest" => push_count(&mut interest, item),
                _ => push_count(&mut preferred, item),
            }
        }
        if !shared_only || sharing_on {
            for asset in self.list("", "all", 200)? {
                if asset.deleted || !domain_matches(domain, domain_of(&asset)) {
                    continue;
                }
                if shared_only && !self.asset_shared(&asset)? {
                    continue;
                }
                if !scope_matches(scope, "collection") {
                    continue;
                }
                for rule in contract_rules(&asset) {
                    let category = rule.get("category").and_then(|v| v.as_str()).unwrap_or("");
                    if !matches!(category, "locked" | "negative" | "flexible") {
                        continue;
                    }
                    let statement = rule
                        .get("description")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_owned();
                    if statement.is_empty() {
                        continue;
                    }
                    let item = StyleItem {
                        statement,
                        polarity: if category == "negative" {
                            "avoid".into()
                        } else if category == "locked" {
                            "required".into()
                        } else {
                            "flexible".into()
                        },
                        domain: domain_of(&asset).into(),
                        scope: "collection".into(),
                        count: 1,
                        evidence: format!("{category} rule"),
                        references: vec![asset.id.clone()],
                    };
                    if category == "negative" {
                        push_count(&mut negative, item);
                    } else {
                        push_count(&mut preferred, item);
                    }
                    if !references.contains(&asset.id) {
                        references.push(asset.id.clone());
                    }
                }
            }
        }
        preferred.sort_by_key(|item| evidence_rank(&item.evidence));
        let mut insufficient = Vec::new();
        if preferred.is_empty() && negative.is_empty() {
            insufficient.push("Insufficient evidence for this domain and scope.".into());
        }
        Ok(StyleProfile {
            domain: domain.to_owned(),
            scope: scope.to_owned(),
            shared_only,
            sharing: if sharing_on { "on" } else { "off" }.into(),
            preferred,
            negative,
            interest,
            insufficient,
            references,
        })
    }

    fn event_is_shareable(&self, event: &Event) -> Result<bool> {
        if !event.share {
            return Ok(false);
        }
        if event.reference_id.is_empty() {
            return Ok(true);
        }
        let Ok(asset) = self.get(&event.reference_id, true) else {
            return Ok(false);
        };
        if asset.deleted {
            return Ok(false);
        }
        self.asset_shared(&asset)
    }

    fn asset_shared(&self, asset: &Asset) -> Result<bool> {
        let Some(collection) = asset.collection.as_deref() else {
            return Ok(false);
        };
        self.is_shared(collection)
    }

    fn events(&self) -> Result<Vec<Event>> {
        let mut stmt = self.db.prepare(
            "SELECT reference_id, domain, scope, polarity, statement, evidence, share
             FROM preference_events WHERE excluded=0 ORDER BY created",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Event {
                reference_id: row.get::<_, Option<String>>(0)?.unwrap_or_default(),
                domain: row.get(1)?,
                scope: row.get(2)?,
                polarity: row.get(3)?,
                statement: row.get(4)?,
                evidence: row.get(5)?,
                share: row.get::<_, i64>(6)? == 1,
            })
        })?;
        let mut events = Vec::new();
        for event in rows {
            let event = event?;
            if event.reference_id.is_empty() {
                events.push(event);
                continue;
            }
            match self.get(&event.reference_id, true) {
                Ok(asset) if !asset.deleted => events.push(event),
                _ => {}
            }
        }
        Ok(events)
    }

    fn insert_event(&mut self, event: EventWrite<'_>) -> Result<()> {
        self.db.execute(
            "INSERT INTO preference_events(id,reference_id,revision,event_type,domain,scope,scope_id,polarity,statement,evidence,share,excluded)
             VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,0)",
            params![
                event.id,
                if event.reference_id.is_empty() { None } else { Some(event.reference_id) },
                event.revision,
                event.event_type,
                event.domain,
                event.scope,
                event.scope_id,
                event.polarity,
                event.statement,
                event.evidence,
                if event.share { 1 } else { 0 }
            ],
        )?;
        Ok(())
    }
}

pub fn render_markdown(profile: &StyleProfile) -> String {
    let mut lines = vec![
        "# Personal style".to_owned(),
        String::new(),
        format!("Domain: {}", profile.domain),
        format!("Scope: {}", profile.scope),
        String::new(),
        "This file is reusable taste for the domain and scope above. DESIGN.md describes one reference.".into(),
        "Unshared collections, private notes, and file paths are omitted.".into(),
        String::new(),
        "## Preferred visual direction".into(),
    ];
    if profile.preferred.is_empty() {
        lines.push("Insufficient evidence.".into());
    }
    for item in &profile.preferred {
        lines.push(format!(
            "- {} ({}, {}, {} observations)",
            item.statement, item.polarity, item.evidence, item.count
        ));
    }
    lines.push(String::new());
    lines.push("## Negative rules".into());
    if profile.negative.is_empty() {
        lines.push("None recorded.".into());
    }
    for item in &profile.negative {
        lines.push(format!(
            "- {} ({}, {} observations)",
            item.statement, item.evidence, item.count
        ));
    }
    lines.push(String::new());
    lines.push("## Evidence and uncertainty".into());
    if profile.insufficient.is_empty() {
        lines.push("Counts above are stored choices and rules, not a preference score.".into());
    }
    for note in &profile.insufficient {
        lines.push(format!("- {note}"));
    }
    lines.push(String::new());
    lines.join("\n")
}

fn push_count(items: &mut Vec<StyleItem>, item: StyleItem) {
    if let Some(existing) = items
        .iter_mut()
        .find(|current| current.statement == item.statement && current.polarity == item.polarity)
    {
        existing.count += item.count;
        for reference in item.references {
            if !existing.references.contains(&reference) {
                existing.references.push(reference);
            }
        }
        if evidence_rank(&item.evidence) < evidence_rank(&existing.evidence) {
            existing.evidence = item.evidence;
        }
        return;
    }
    items.push(item);
}

fn evidence_rank(evidence: &str) -> u8 {
    match evidence {
        "explicit" => 0,
        "accepted" => 1,
        "locked rule" => 2,
        "flexible rule" => 3,
        "negative rule" => 3,
        "favorite" => 4,
        _ => 5,
    }
}

fn domain_matches(filter: &str, value: &str) -> bool {
    filter == "global" || value == "global" || filter == value
}

fn scope_matches(filter: &str, value: &str) -> bool {
    filter == value
}

pub fn domain_of(asset: &Asset) -> &'static str {
    match asset.design_type.as_str() {
        "website" => "web",
        "photography" => "photography",
        "illustration" => "illustration",
        "branding" => "branding",
        "editorial" => "editorial",
        "presentation" => "presentation",
        _ => "global",
    }
}

fn domain_name(value: &str) -> Result<&str> {
    match value {
        "global" | "web" | "photography" | "illustration" | "branding" | "editorial"
        | "presentation" => Ok(value),
        _ => bail!("Unknown design domain"),
    }
}

fn scope_name(value: &str) -> Result<&str> {
    match value {
        "global" | "domain" | "collection" | "project" => Ok(value),
        _ => bail!("Unknown preference scope"),
    }
}

fn polarity_name(value: &str) -> Result<&str> {
    match value {
        "prefer" | "avoid" | "required" | "flexible" | "interest" => Ok(value),
        _ => bail!("Unknown preference polarity"),
    }
}

fn clean_statement(value: &str) -> Result<String> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 240 || value.contains('\0') {
        bail!("Preference text is empty or too long");
    }
    Ok(value.to_owned())
}

fn contract_rules(asset: &Asset) -> Vec<Value> {
    asset
        .analysis
        .get("contract")
        .and_then(|contract| contract.get("rules"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{Context, Result};

    #[test]
    fn explicit_preference_outranks_and_private_stays_out() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let asset = library.import_image(
            "Warm editorial",
            include_bytes!("../../../fixtures/forma.png"),
        )?;
        let private = library.create_collection("Private")?;
        let shared = library.create_collection("Shared")?;
        library.update(
            &asset.id,
            crate::Changes {
                collection: Some(private.id.clone()),
                design_type: Some("editorial".into()),
                ..crate::Changes::default()
            },
        )?;
        library.add_preference(
            "editorial",
            "global",
            "prefer",
            "Warm paper and one clay accent",
            Some(&asset.id),
            true,
        )?;
        library.add_preference(
            "web",
            "global",
            "avoid",
            "Decorative illustrations",
            None,
            true,
        )?;
        library.add_preference(
            "web",
            "global",
            "prefer",
            "Monochrome dashboards",
            None,
            true,
        )?;
        let local = library.style_profile("global", "global", false)?;
        assert!(local
            .preferred
            .iter()
            .any(|item| item.statement.contains("Warm paper")));
        assert!(local
            .negative
            .iter()
            .any(|item| item.statement.contains("Decorative")));
        assert!(local
            .preferred
            .iter()
            .any(|item| item.statement.contains("Monochrome")));
        let editorial = library.style_profile("editorial", "global", false)?;
        assert!(editorial
            .preferred
            .iter()
            .any(|item| item.statement.contains("Warm paper")));
        assert!(!editorial
            .preferred
            .iter()
            .any(|item| item.statement.contains("Monochrome")));
        let shared_profile = library.style_profile("global", "global", true)?;
        assert_eq!(shared_profile.sharing, "off");
        assert!(shared_profile.preferred.is_empty());
        library.set_style_shared(true)?;
        let shared_profile = library.style_profile("global", "global", true)?;
        assert!(shared_profile
            .negative
            .iter()
            .any(|item| item.statement.contains("Decorative")));
        assert!(!shared_profile.references.iter().any(|id| id == &asset.id));
        library.set_share(&shared.id, true, false)?;
        library.update(
            &asset.id,
            crate::Changes {
                collection: Some(shared.id),
                ..crate::Changes::default()
            },
        )?;
        let shared_profile = library.style_profile("editorial", "global", true)?;
        assert!(shared_profile.references.iter().any(|id| id == &asset.id));
        let stored = library
            .preferences("web", "global")?
            .into_iter()
            .find(|record| record.statement.contains("Monochrome"))
            .context("missing event")?
            .id;
        library.update_preference(
            &stored,
            "web",
            "global",
            "prefer",
            "Monochrome dashboards, revised",
            true,
        )?;
        assert!(library
            .preferences("editorial", "global")?
            .iter()
            .all(|record| { !record.statement.contains("Monochrome") }));
        library.remove_preference(&stored)?;
        let after = library.style_profile("web", "global", false)?;
        assert!(!after
            .preferred
            .iter()
            .any(|item| item.statement.contains("Monochrome")));
        let markdown = render_markdown(&library.style_profile("global", "global", false)?);
        assert!(markdown.contains("Warm paper"));
        assert!(!markdown.contains(&library.root.display().to_string()));
        assert!(!markdown.contains('%'));
        Ok(())
    }
}
