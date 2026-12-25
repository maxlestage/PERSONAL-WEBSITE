//! Le profil public : `content/profile/profile.json`.

use std::path::Path;

use portfolio_core::{Error, Result, check_external_url};
use serde::Deserialize;

use crate::{Translations, check_text, check_texts, file_name, parse_json, read};

/// La présentation personnelle et les liens publics.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub name: String,
    /// Une adresse publique, seulement si elle a été choisie.
    #[serde(default)]
    pub email: Option<String>,
    pub links: Vec<ProfileLink>,
    pub translations: Translations<ProfileText>,
}

/// Un lien professionnel.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileLink {
    pub label: String,
    pub url: String,
}

/// Les textes du profil dans une langue.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileText {
    pub role: String,
    pub intro: Vec<String>,
    pub approach: Vec<String>,
    pub philosophy: Vec<String>,
    pub goals: Vec<String>,
}

/// Lit le profil et valide tous ses champs.
pub fn parse(file: &str, json: &str) -> Result<Profile> {
    let profile: Profile = parse_json(file, json)?;
    check_text(file, "name", &profile.name)?;
    if let Some(email) = &profile.email {
        check_external_url(&format!("mailto:{email}"))?;
    }
    for link in &profile.links {
        check_text(file, "label", &link.label)?;
        check_external_url(&link.url)?;
    }
    if profile.translations.iter().next().is_none() {
        return Err(Error::content(file, "aucune traduction"));
    }
    for (_, text) in profile.translations.iter() {
        check_text(file, "role", &text.role)?;
        check_texts(file, "intro", &text.intro)?;
        check_texts(file, "approach", &text.approach)?;
        check_texts(file, "philosophy", &text.philosophy)?;
        check_texts(file, "goals", &text.goals)?;
    }
    Ok(profile)
}

pub(crate) fn load(path: &Path) -> Result<Profile> {
    parse(&file_name(path), &read(path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VALID: &str = r#"{
        "name": "Maxime Lestage",
        "links": [{ "label": "GitHub", "url": "https://github.com/maxlestage" }],
        "translations": {
            "fr": {
                "role": "Ingénieur R&D",
                "intro": ["a"],
                "approach": ["b"],
                "philosophy": ["c"],
                "goals": ["d"]
            }
        }
    }"#;

    #[test]
    fn links_are_checked() {
        assert!(parse("profile.json", VALID).is_ok());
        let bad = VALID.replace("https://github.com/maxlestage", "javascript:alert(1)");
        assert!(parse("profile.json", &bad).is_err());
    }
}
