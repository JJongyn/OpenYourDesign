use crate::Asset;
use serde_json::{json, Value};

pub fn design_context(asset: &Asset, detail: &str) -> Value {
    let summary = json!({
        "id": asset.id,
        "title": clip(&asset.title, 120),
        "kind": asset.kind,
        "design_type": asset.design_type,
        "summary": clip(asset.summary.as_deref().unwrap_or(""), 160),
    });
    if detail != "standard" && detail != "full" {
        return summary;
    }
    let rules = rules_of(asset)
        .into_iter()
        .map(|rule| {
            json!({
                "id": rule.get("id").and_then(Value::as_str).unwrap_or(""),
                "category": rule.get("category").and_then(Value::as_str).unwrap_or(""),
                "description": clip(rule.get("description").and_then(Value::as_str).unwrap_or(""), 180),
            })
        })
        .collect::<Vec<_>>();
    let mut value = summary;
    if let Some(object) = value.as_object_mut() {
        object.insert("revision_id".into(), json!(asset.revision));
        object.insert(
            "palette".into(),
            json!(asset.palette.iter().take(8).cloned().collect::<Vec<_>>()),
        );
        object.insert("rules".into(), Value::Array(rules));
    }
    if detail != "full" {
        return value;
    }
    let fields = asset
        .analysis
        .get("fields")
        .and_then(Value::as_object)
        .map(|fields| {
            fields
                .iter()
                .map(|(key, field)| {
                    (
                        key.clone(),
                        json!({
                            "source": field.get("source").and_then(Value::as_str).unwrap_or("UNKNOWN"),
                            "text": clip(field.get("text").and_then(Value::as_str).unwrap_or(""), 400),
                        }),
                    )
                })
                .collect::<serde_json::Map<_, _>>()
        })
        .unwrap_or_default();
    if let Some(object) = value.as_object_mut() {
        object.insert("fields".into(), Value::Object(fields));
        object.insert(
            "contract".into(),
            asset
                .analysis
                .get("contract")
                .cloned()
                .unwrap_or(json!({"rules": []})),
        );
        object.insert("width".into(), json!(asset.width));
        object.insert("height".into(), json!(asset.height));
        object.insert(
            "evidence_measurements".into(),
            json!(asset
                .evidence
                .get("measurements")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0)),
        );
    }
    value
}

pub fn context_bytes(asset: &Asset, detail: &str) -> usize {
    serde_json::to_string(&design_context(asset, detail))
        .map(|text| text.len())
        .unwrap_or(0)
}

fn rules_of(asset: &Asset) -> Vec<Value> {
    asset
        .analysis
        .get("contract")
        .and_then(|contract| contract.get("rules"))
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
}

fn clip(text: &str, max: usize) -> String {
    text.chars().take(max).collect()
}

pub fn resolve_design_context(
    library: &crate::Library,
    description: &str,
    domain: &str,
    scope: &str,
    reference_ids: &[String],
    max_bytes: usize,
) -> Result<Value, anyhow::Error> {
    use anyhow::bail;
    let max_bytes = max_bytes.clamp(400, 20_000);
    let profile = library.style_profile(domain, scope, true)?;
    let mut references = Vec::new();
    let mut locked = Vec::new();
    let mut flexible = Vec::new();
    let mut negative_rules = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    let candidates = if reference_ids.is_empty() {
        library.search(description, "all", 8, 0, "", "")?
    } else {
        reference_ids
            .iter()
            .take(8)
            .filter_map(|id| library.get(id, false).ok())
            .collect()
    };
    for asset in candidates {
        if asset.deleted || !seen.insert(asset.id.clone()) {
            continue;
        }
        if reference_ids.is_empty()
            && domain != "global"
            && crate::style::domain_of(&asset) != domain
            && crate::style::domain_of(&asset) != "global"
        {
            continue;
        }
        let shared = asset
            .collection
            .as_deref()
            .map(|id| library.is_shared(id).unwrap_or(false))
            .unwrap_or(false);
        if !shared {
            continue;
        }
        references.push(design_context(&asset, "summary"));
        for rule in rules_of(&asset) {
            let category = rule.get("category").and_then(Value::as_str).unwrap_or("");
            let item = json!({
                "id": rule.get("id").and_then(Value::as_str).unwrap_or(""),
                "description": clip(rule.get("description").and_then(Value::as_str).unwrap_or(""), 180),
                "reference_id": asset.id,
            });
            match category {
                "locked" => locked.push(item),
                "negative" => negative_rules.push(item),
                "flexible" => flexible.push(item),
                _ => {}
            }
        }
        if references.len() == 5 {
            break;
        }
    }
    let preferences = profile
        .preferred
        .iter()
        .chain(profile.negative.iter())
        .map(|item| {
            json!({
                "statement": item.statement,
                "polarity": item.polarity,
                "evidence": item.evidence,
                "count": item.count,
            })
        })
        .collect::<Vec<_>>();
    let value = json!({
        "project_requirement": clip(description, 400),
        "priority": "The written project requirement outranks general taste. Locked rules stay visible beside it.",
        "domain": profile.domain,
        "scope": profile.scope,
        "sharing": profile.sharing,
        "preferences": preferences,
        "references": references,
        "locked": locked,
        "flexible": flexible,
        "negative": negative_rules,
        "unknown": profile.insufficient,
        "detail": "compact",
        "matching": "Stored title and text search. This is not a semantic model.",
    });
    let encoded = serde_json::to_string(&value)?;
    if encoded.len() > max_bytes {
        bail!(
            "Context exceeds the response budget. Ask for fewer references or a larger budget. No partial specification was returned."
        );
    }
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Library;
    use anyhow::Result;

    #[test]
    fn summary_is_smaller_than_full_and_omits_notes() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        let asset =
            library.import_image("Editorial", include_bytes!("../../../fixtures/forma.png"))?;
        library.revise(
            &asset.id,
            "A warm editorial field.",
            "Use the paper field.",
            "manual",
        )?;
        let asset = library.get(&asset.id, false)?;
        let summary = design_context(&asset, "summary");
        let full = design_context(&asset, "full");
        let summary_bytes = context_bytes(&asset, "summary");
        let standard_bytes = context_bytes(&asset, "standard");
        let full_bytes = context_bytes(&asset, "full");
        assert!(summary_bytes < standard_bytes);
        assert!(standard_bytes <= full_bytes);
        assert!(summary.get("note").is_none());
        assert!(full.get("fields").is_some() || full.get("contract").is_some());
        let encoded = serde_json::to_string(&summary)?;
        assert!(!encoded.contains("file://"));
        assert!(!encoded.contains(&library.root.display().to_string()));
        let _ = (summary_bytes, full);
        Ok(())
    }

    #[test]
    fn compact_context_keeps_domains_apart_and_refuses_a_tiny_budget() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let mut library = Library::open(dir.path().to_owned())?;
        library.add_preference(
            "web",
            "global",
            "prefer",
            "Dark interfaces for developer tools",
            None,
            true,
        )?;
        library.add_preference(
            "editorial",
            "global",
            "avoid",
            "Decorative illustrations",
            None,
            true,
        )?;
        library.set_style_shared(true)?;
        let value =
            resolve_design_context(&library, "developer dashboard", "web", "global", &[], 8000)?;
        let text = serde_json::to_string(&value)?;
        assert!(text.contains("Dark interfaces"));
        assert!(!text.contains("Decorative illustrations"));
        assert!(text.contains("not a semantic model"));
        assert!(
            resolve_design_context(&library, "developer dashboard", "web", "global", &[], 400)
                .is_err()
        );
        Ok(())
    }
}
