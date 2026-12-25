//! Les technologies : `content/technologies/technologies.json`.

use std::path::Path;

use portfolio_core::{Error, Result};
use serde::Deserialize;

use crate::{Translations, check_slug, check_text, check_texts, file_name, parse_json, read};

/// Une famille de technologies (langages, frameworks, systèmes…).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TechnologyGroup {
    pub id: String,
    pub title: Translations<String>,
    pub items: Vec<String>,
}

/// Lit les familles de technologies et valide tous leurs champs.
pub fn parse(file: &str, json: &str) -> Result<Vec<TechnologyGroup>> {
    let groups: Vec<TechnologyGroup> = parse_json(file, json)?;
    if groups.is_empty() {
        return Err(Error::content(file, "aucune technologie"));
    }
    for group in &groups {
        check_slug(file, &group.id)?;
        check_texts(file, "items", &group.items)?;
        if group.title.iter().next().is_none() {
            return Err(Error::content(file, "aucune traduction"));
        }
        for (_, title) in group.title.iter() {
            check_text(file, "title", title)?;
        }
    }
    Ok(groups)
}

pub(crate) fn load(path: &Path) -> Result<Vec<TechnologyGroup>> {
    parse(&file_name(path), &read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_need_a_title_and_items() {
        let valid = r#"[{ "id": "languages", "title": { "fr": "Langages" }, "items": ["Rust"] }]"#;
        assert_eq!(parse("t.json", valid).unwrap().len(), 1);
        for (from, to) in [("[\"Rust\"]", "[]"), ("{ \"fr\": \"Langages\" }", "{}")] {
            assert!(parse("t.json", &valid.replace(from, to)).is_err(), "{to}");
        }
        assert!(parse("t.json", "[]").is_err());
    }
}
