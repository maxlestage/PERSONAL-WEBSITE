//! Le parcours : `content/profile/timeline.json`.

use std::path::Path;

use portfolio_core::{Error, Result, check_external_url};
use serde::Deserialize;

use crate::{Translations, check_date, check_text, file_name, parse_json, read};

/// Une étape du parcours, toujours accompagnée d'une source vérifiable.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimelineEntry {
    /// `AAAA-MM-JJ`, ou absente quand la source ne la donne pas.
    #[serde(default)]
    pub date: Option<String>,
    pub source: String,
    pub translations: Translations<TimelineText>,
}

/// Les textes d'une étape dans une langue.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimelineText {
    pub title: String,
    pub text: String,
}

/// Lit le parcours et valide tous ses champs.
pub fn parse(file: &str, json: &str) -> Result<Vec<TimelineEntry>> {
    let timeline: Vec<TimelineEntry> = parse_json(file, json)?;
    for entry in &timeline {
        if let Some(date) = &entry.date {
            check_date(file, date)?;
        }
        check_external_url(&entry.source)?;
        if entry.translations.iter().next().is_none() {
            return Err(Error::content(file, "aucune traduction"));
        }
        for (_, text) in entry.translations.iter() {
            check_text(file, "title", &text.title)?;
            check_text(file, "text", &text.text)?;
        }
    }
    Ok(timeline)
}

pub(crate) fn load(path: &Path) -> Result<Vec<TimelineEntry>> {
    parse(&file_name(path), &read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_needs_a_source() {
        let valid = r#"[{
            "source": "https://github.com/maxlestage",
            "translations": { "fr": { "title": "a", "text": "b" } }
        }]"#;
        assert_eq!(parse("t.json", valid).unwrap().len(), 1);
        let without = valid.replace("\"source\": \"https://github.com/maxlestage\",", "");
        assert!(parse("t.json", &without).is_err());
    }
}
