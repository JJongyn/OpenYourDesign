use crate::{value, Asset, Library};
use anyhow::{bail, Context, Result};
use rusqlite::params;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use uuid::Uuid;

pub const ROLES: &[&str] = &[
    "layout",
    "components",
    "colors",
    "typography",
    "imagery",
    "motion",
    "mood",
    "branding",
    "overall",
];

#[derive(Clone, Serialize, Deserialize)]
pub struct RolePick {
    pub role: String,
    pub priority: u8,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct KitMember {
    pub asset_id: String,
    pub roles: Vec<RolePick>,
}

#[derive(Serialize, Clone)]
pub struct Kit {
    pub id: String,
    pub name: String,
    pub members: Value,
    pub output: Value,
    pub created: String,
    pub updated: String,
}

fn rule_text(asset: &Asset, role: &str) -> String {
    let analysis = &asset.analysis;
    let field = match role {
        "colors" => return asset.palette.join(", "),
        "layout" => "layout",
        "components" => "components",
        "typography" => "typography",
        "imagery" => "imagery",
        "motion" => "motion",
        "mood" => "mood",
        "branding" => "identity",
        "overall" => "visual_intent",
        _ => "identity",
    };
    analysis["fields"][field]["text"]
        .as_str()
        .filter(|text| !text.is_empty())
        .unwrap_or("unknown")
        .to_owned()
}

pub fn compose(
    assets: &[Asset],
    members: &[KitMember],
    overrides: &BTreeMap<String, String>,
) -> Result<Value> {
    if members.is_empty() || members.len() > 12 {
        bail!("Choose between 1 and 12 references");
    }
    let mut resolved = serde_json::Map::new();
    let mut conflicts = Vec::new();
    let mut used = Vec::new();
    for role in ROLES {
        let mut candidates = Vec::new();
        for member in members {
            for pick in &member.roles {
                if pick.role == *role && (1..=9).contains(&pick.priority) {
                    let asset = assets.iter().find(|asset| asset.id == member.asset_id);
                    if let Some(asset) = asset {
                        candidates.push((pick.priority, asset));
                    }
                }
            }
        }
        if candidates.is_empty() {
            continue;
        }
        if let Some(chosen_id) = overrides.get(*role) {
            let Some((_, asset)) = candidates.iter().find(|(_, asset)| asset.id == *chosen_id)
            else {
                bail!("The override for {role} is not one of the references assigned to that role");
            };
            resolved.insert((*role).to_owned(), choice(asset, role, true));
            used.push(
                json!({"role": role, "asset_id": asset.id, "title": asset.title, "override": true}),
            );
            continue;
        }
        let best = candidates
            .iter()
            .map(|(priority, _)| *priority)
            .min()
            .unwrap_or(9);
        let winners: Vec<_> = candidates
            .iter()
            .filter(|(priority, _)| *priority == best)
            .map(|(_, asset)| *asset)
            .collect();
        let distinct: Vec<_> = {
            let mut seen = Vec::new();
            for asset in &winners {
                let text = rule_text(asset, role);
                if !seen.contains(&text) {
                    seen.push(text);
                }
            }
            seen
        };
        if winners.len() > 1 && distinct.len() > 1 {
            conflicts.push(json!({
                "role": role,
                "reason": "The highest priority references disagree, so they were not merged.",
                "choices": winners.iter().map(|asset| json!({"asset_id": asset.id, "title": asset.title, "rule": rule_text(asset, role)})).collect::<Vec<_>>()
            }));
            continue;
        }
        let asset = winners[0];
        resolved.insert((*role).to_owned(), choice(asset, role, false));
        used.push(
            json!({"role": role, "asset_id": asset.id, "title": asset.title, "override": false}),
        );
    }
    let prompt = render_prompt(&resolved, &conflicts);
    let design_md = format!("# Design kit\n\n{prompt}\n");
    Ok(json!({
        "prompt": prompt,
        "design_md": design_md,
        "tokens": tokens(&resolved),
        "manifest": {"roles": used, "source": "deterministic"},
        "roles": resolved,
        "conflicts": conflicts,
        "overrides": overrides,
    }))
}

fn choice(asset: &Asset, role: &str, user_override: bool) -> Value {
    json!({
        "asset_id": asset.id,
        "title": asset.title,
        "rule": rule_text(asset, role),
        "source": if role == "colors" { "OBSERVED" } else { asset.analysis["fields"][if role == "overall" {"visual_intent"} else {role}].get("source").and_then(Value::as_str).unwrap_or("UNKNOWN") },
        "override": user_override
    })
}

fn tokens(resolved: &serde_json::Map<String, Value>) -> Value {
    let colors = resolved.get("colors").map(|color| {
        json!({"source_asset": color["asset_id"], "source_title": color["title"], "values": color["rule"].as_str().unwrap_or("").split(", ").filter(|s| !s.is_empty()).collect::<Vec<_>>()})
    });
    json!({"measured": {"colors": colors}, "recommended": {}})
}

fn render_prompt(resolved: &serde_json::Map<String, Value>, conflicts: &[Value]) -> String {
    let mut lines = vec!["Unified design specification".to_owned(), "This kit was composed locally. Each rule names the reference it came from. Disagreeing rules are listed as conflicts and were not blended.".to_owned()];
    for role in ROLES {
        if let Some(choice) = resolved.get(*role) {
            lines.push(format!(
                "\n{role}\nFrom {} ({}): {}",
                choice["title"].as_str().unwrap_or("Untitled"),
                choice["asset_id"].as_str().unwrap_or(""),
                choice["rule"].as_str().unwrap_or("unknown")
            ));
        }
    }
    if !conflicts.is_empty() {
        lines.push("\nConflicts".into());
        for conflict in conflicts {
            lines.push(format!(
                "- {}: {}",
                conflict["role"].as_str().unwrap_or("role"),
                conflict["reason"].as_str().unwrap_or("")
            ));
            if let Some(choices) = conflict["choices"].as_array() {
                for choice in choices {
                    lines.push(format!(
                        "  - {} — {}",
                        choice["title"].as_str().unwrap_or("Untitled"),
                        choice["rule"].as_str().unwrap_or("unknown")
                    ));
                }
            }
        }
        lines.push(
            "Choose one reference for each conflict before treating the kit as a single system."
                .into(),
        );
    }
    lines.join("\n")
}

impl Library {
    pub fn create_kit(
        &mut self,
        name: &str,
        members: &[KitMember],
        overrides: BTreeMap<String, String>,
    ) -> Result<Kit> {
        let name = value(name, 80, true)?.to_owned();
        let mut assets = Vec::new();
        for member in members {
            for pick in &member.roles {
                if !ROLES.contains(&pick.role.as_str()) {
                    bail!("Unknown design role");
                }
            }
            assets.push(self.get(&member.asset_id, false)?);
        }
        let output = compose(&assets, members, &overrides)?;
        let id = Uuid::new_v4().to_string();
        self.db.execute(
            "INSERT INTO kits(id,name,members,output) VALUES(?1,?2,?3,?4)",
            params![
                id,
                name,
                serde_json::to_string(members)?,
                output.to_string()
            ],
        )?;
        self.kit(&id)
    }

    /// Recomposes from the current references, so later analysis and conflict choices apply.
    pub fn recompose_kit(&mut self, id: &str, overrides: BTreeMap<String, String>) -> Result<Kit> {
        let kit = self.kit(id)?;
        let members: Vec<KitMember> =
            serde_json::from_value(kit.members).context("Design kit members are invalid")?;
        let mut assets = Vec::new();
        for member in &members {
            assets.push(
                self.get(&member.asset_id, false)
                    .context("A reference in this kit is no longer in the library")?,
            );
        }
        let output = compose(&assets, &members, &overrides)?;
        self.db.execute(
            "UPDATE kits SET output=?2, updated=CURRENT_TIMESTAMP WHERE id=?1",
            params![id, output.to_string()],
        )?;
        self.kit(id)
    }

    pub fn delete_kit(&mut self, id: &str) -> Result<()> {
        Uuid::parse_str(id).context("Invalid design kit")?;
        if self.db.execute("DELETE FROM kits WHERE id=?1", [id])? == 0 {
            bail!("Design kit not found");
        }
        Ok(())
    }

    pub fn kits(&self) -> Result<Vec<Kit>> {
        let mut stmt = self
            .db
            .prepare("SELECT id,name,members,output,created,updated FROM kits ORDER BY updated DESC LIMIT 100")?;
        let rows = stmt.query_map([], kit_row)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    pub fn kit(&self, id: &str) -> Result<Kit> {
        Uuid::parse_str(id).context("Invalid design kit")?;
        self.db
            .query_row(
                "SELECT id,name,members,output,created,updated FROM kits WHERE id=?1",
                [id],
                kit_row,
            )
            .optional()
            .map_err(anyhow::Error::from)?
            .context("Design kit not found")
    }
}

fn kit_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<Kit> {
    let members: String = row.get(2)?;
    let output: String = row.get(3)?;
    Ok(Kit {
        id: row.get(0)?,
        name: row.get(1)?,
        members: serde_json::from_str(&members).unwrap_or_else(|_| json!([])),
        output: serde_json::from_str(&output).unwrap_or_else(|_| json!({})),
        created: row.get(4)?,
        updated: row.get(5)?,
    })
}

use rusqlite::OptionalExtension;

pub fn kit_in_collection(library: &Library, kit: &Kit, collection: &str) -> bool {
    let Ok(members) = serde_json::from_value::<Vec<KitMember>>(kit.members.clone()) else {
        return false;
    };
    members.iter().all(|member| {
        library
            .get(&member.asset_id, false)
            .ok()
            .and_then(|asset| asset.collection)
            .as_deref()
            == Some(collection)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conflicting_palettes_stay_separate_until_a_choice() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let a = library.import_image(
            "Layout source",
            include_bytes!("../../../fixtures/forma.png"),
        )?;
        let b = library.import_image(
            "Color source",
            include_bytes!("../../../fixtures/ochre.png"),
        )?;
        assert_ne!(a.palette, b.palette);
        let members = vec![
            KitMember {
                asset_id: a.id.clone(),
                roles: vec![
                    RolePick {
                        role: "layout".into(),
                        priority: 1,
                    },
                    RolePick {
                        role: "colors".into(),
                        priority: 1,
                    },
                ],
            },
            KitMember {
                asset_id: b.id.clone(),
                roles: vec![
                    RolePick {
                        role: "colors".into(),
                        priority: 1,
                    },
                    RolePick {
                        role: "typography".into(),
                        priority: 1,
                    },
                ],
            },
        ];
        let blocked = compose(&[a.clone(), b.clone()], &members, &BTreeMap::new())?;
        assert!(blocked["conflicts"]
            .as_array()
            .unwrap()
            .iter()
            .any(|item| item["role"] == "colors"));
        assert!(blocked["roles"].get("colors").is_none());
        assert_eq!(blocked["roles"]["layout"]["asset_id"], a.id);
        let mut overrides = BTreeMap::new();
        overrides.insert("colors".into(), b.id.clone());
        let chosen = compose(&[a.clone(), b.clone()], &members, &overrides)?;
        assert!(chosen["conflicts"].as_array().unwrap().is_empty());
        assert_eq!(chosen["roles"]["colors"]["asset_id"], b.id);
        assert!(
            !chosen["roles"]["colors"]["rule"]
                .as_str()
                .unwrap()
                .contains(&a.palette[0])
                || chosen["roles"]["colors"]["rule"].as_str().unwrap() == b.palette.join(", ")
        );
        let kit = library.create_kit("Studio kit", &members, overrides)?;
        assert!(kit.output["prompt"].as_str().unwrap().contains(&b.title));
        assert!(library.kit(&kit.id).is_ok());
        let reopened = library.recompose_kit(&kit.id, BTreeMap::new())?;
        assert!(!reopened.output["conflicts"].as_array().unwrap().is_empty());
        let mut pick_a = BTreeMap::new();
        pick_a.insert("colors".into(), a.id.clone());
        let resolved = library.recompose_kit(&kit.id, pick_a)?;
        assert_eq!(resolved.output["roles"]["colors"]["asset_id"], a.id);
        library.delete_kit(&kit.id)?;
        assert!(library.kit(&kit.id).is_err());
        assert!(library.delete_kit(&kit.id).is_err());
        Ok(())
    }
}
