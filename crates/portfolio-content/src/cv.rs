//! Le CV : `content/profile/cv.json`, repris de maxlestage/mon-cv-facile.

use std::path::Path;

use portfolio_core::Result;
use portfolio_i18n::Locale;
use serde::Deserialize;

use crate::{check_text, file_name, parse_json, read};

/// Un texte du CV. Les trois langues sont obligatoires.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Text {
    pub fr: String,
    pub en: String,
    pub es: String,
}

impl Text {
    /// Le texte dans une langue.
    pub fn get(&self, locale: Locale) -> &str {
        match locale {
            Locale::Fr => &self.fr,
            Locale::En => &self.en,
            Locale::Es => &self.es,
        }
    }

    fn check(&self, file: &str, field: &str) -> Result<()> {
        for locale in Locale::ALL {
            check_text(file, field, self.get(locale))?;
        }
        Ok(())
    }
}

/// Un poste ou une formation.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Step {
    /// L'entreprise ou l'école : un nom propre, commun aux trois langues.
    pub organization: String,
    pub role: Text,
    pub period: Text,
    #[serde(default)]
    pub location: Option<Text>,
    #[serde(default)]
    pub details: Vec<Text>,
    #[serde(default)]
    pub stack: Vec<String>,
}

impl Step {
    fn check(&self, file: &str) -> Result<()> {
        check_text(file, "organization", &self.organization)?;
        self.role.check(file, "role")?;
        self.period.check(file, "period")?;
        if let Some(location) = &self.location {
            location.check(file, "location")?;
        }
        for detail in &self.details {
            detail.check(file, "details")?;
        }
        for name in &self.stack {
            check_text(file, "stack", name)?;
        }
        Ok(())
    }
}

/// Un intitulé et son texte : information pratique, atout ou langue parlée.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detail {
    pub name: Text,
    pub text: Text,
}

/// Le CV complet, du plus récent au plus ancien.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cv {
    pub title: Text,
    pub summary: Text,
    pub notes: Vec<Text>,
    pub facts: Vec<Detail>,
    pub experiences: Vec<Step>,
    pub education: Vec<Step>,
    pub other_experiences: Vec<Step>,
    pub strengths: Vec<Detail>,
    pub languages: Vec<Detail>,
    pub interests: Vec<Text>,
}

/// Lit le CV et valide tous ses champs.
pub fn parse(file: &str, json: &str) -> Result<Cv> {
    let cv: Cv = parse_json(file, json)?;
    cv.title.check(file, "title")?;
    cv.summary.check(file, "summary")?;
    for note in &cv.notes {
        note.check(file, "notes")?;
    }
    for interest in &cv.interests {
        interest.check(file, "interests")?;
    }
    let steps = [&cv.experiences, &cv.education, &cv.other_experiences];
    for step in steps.into_iter().flatten() {
        step.check(file)?;
    }
    let details = [&cv.facts, &cv.strengths, &cv.languages];
    for detail in details.into_iter().flatten() {
        detail.name.check(file, "name")?;
        detail.text.check(file, "text")?;
    }
    Ok(cv)
}

pub(crate) fn load(path: &Path) -> Result<Cv> {
    parse(&file_name(path), &read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"{
        "title": { "fr": "a", "en": "b", "es": "c" },
        "summary": { "fr": "a", "en": "b", "es": "c" },
        "notes": [], "facts": [], "strengths": [], "languages": [], "interests": [],
        "experiences": [{
            "organization": "Orange",
            "role": { "fr": "Ingénieur", "en": "Engineer", "es": "Ingeniero" },
            "period": { "fr": "2022", "en": "2022", "es": "2022" }
        }],
        "education": [], "other_experiences": []
    }"#;

    #[test]
    fn a_missing_language_or_html_is_refused() {
        let cv = parse("cv.json", VALID).unwrap();
        assert_eq!(cv.experiences[0].role.get(Locale::Es), "Ingeniero");
        for (from, to) in [
            (", \"es\": \"Ingeniero\"", ""),
            ("Ingeniero", " "),
            ("Ingeniero", "<b>Ingeniero</b>"),
        ] {
            let bad = VALID.replace(from, to);
            assert!(parse("cv.json", &bad).is_err(), "{to:?}");
        }
    }
}
