//! Les contenus du portfolio, lus dans `content/` et validés avant la génération.

#![forbid(unsafe_code)]

pub mod articles;
pub mod cv;
pub mod profile;
pub mod projects;
pub mod technologies;
pub mod timeline;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use portfolio_core::{Error, Result, is_valid_slug};
use portfolio_i18n::Locale;
use serde::Deserialize;
use serde::de::DeserializeOwned;

pub use articles::Article;
pub use cv::Cv;
pub use profile::Profile;
pub use projects::{Project, ProjectCategory, ProjectStatus};
pub use technologies::TechnologyGroup;
pub use timeline::TimelineEntry;

/// Un contenu traduit. Une langue absente est signalée au visiteur.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Translations<T> {
    #[serde(default = "none")]
    pub fr: Option<T>,
    #[serde(default = "none")]
    pub en: Option<T>,
    #[serde(default = "none")]
    pub es: Option<T>,
}

fn none<T>() -> Option<T> {
    None
}

impl<T> Translations<T> {
    /// La traduction exacte, si elle existe.
    pub fn exact(&self, locale: Locale) -> Option<&T> {
        match locale {
            Locale::Fr => self.fr.as_ref(),
            Locale::En => self.en.as_ref(),
            Locale::Es => self.es.as_ref(),
        }
    }

    /// La traduction demandée, sinon la première disponible, avec sa langue.
    pub fn best(&self, locale: Locale) -> Option<(Locale, &T)> {
        std::iter::once(locale)
            .chain(Locale::ALL)
            .find_map(|l| self.exact(l).map(|text| (l, text)))
    }

    /// Les traductions présentes.
    pub fn iter(&self) -> impl Iterator<Item = (Locale, &T)> {
        Locale::ALL
            .into_iter()
            .filter_map(|l| self.exact(l).map(|text| (l, text)))
    }
}

/// Tous les contenus du site.
#[derive(Clone, Debug)]
pub struct Content {
    pub profile: Profile,
    pub cv: Cv,
    /// Les projets mis en avant d'abord, puis dans l'ordre éditorial.
    pub projects: Vec<Project>,
    /// Les articles, du plus récent au plus ancien.
    pub articles: Vec<Article>,
    pub technologies: Vec<TechnologyGroup>,
    pub timeline: Vec<TimelineEntry>,
}

impl Content {
    /// Lit et valide tous les contenus de `dir`.
    pub fn load(dir: &Path) -> Result<Content> {
        let profile_dir = dir.join("profile");
        let known = ["cv.json", "profile.json", "timeline.json"];
        for file in entries(&profile_dir)? {
            if !known.contains(&file_name(&file).as_str()) {
                return Err(unexpected(&file));
            }
        }
        let technologies_dir = dir.join("technologies");
        for file in entries(&technologies_dir)? {
            if file_name(&file) != "technologies.json" {
                return Err(unexpected(&file));
            }
        }
        let content = Content {
            profile: profile::load(&profile_dir.join("profile.json"))?,
            cv: cv::load(&profile_dir.join("cv.json"))?,
            projects: projects::load(&dir.join("projects"))?,
            articles: articles::load(&dir.join("articles"))?,
            technologies: technologies::load(&technologies_dir.join("technologies.json"))?,
            timeline: timeline::load(&profile_dir.join("timeline.json"))?,
        };
        content.check_references()?;
        Ok(content)
    }

    /// Le projet d'un identifiant.
    pub fn project(&self, slug: &str) -> Option<&Project> {
        self.projects.iter().find(|p| p.slug == slug)
    }

    /// L'article d'un identifiant.
    pub fn article(&self, slug: &str) -> Option<&Article> {
        self.articles.iter().find(|a| a.slug == slug)
    }

    fn check_references(&self) -> Result<()> {
        let projects: BTreeSet<&str> = self.projects.iter().map(|p| p.slug.as_str()).collect();
        let articles: BTreeSet<&str> = self.articles.iter().map(|a| a.slug.as_str()).collect();
        for project in &self.projects {
            check_related(&project.slug, &project.related, &projects)?;
        }
        for article in &self.articles {
            check_related(&article.slug, &article.meta.related, &articles)?;
        }
        Ok(())
    }
}

fn check_related(slug: &str, related: &[String], known: &BTreeSet<&str>) -> Result<()> {
    match related
        .iter()
        .find(|r| r.as_str() == slug || !known.contains(r.as_str()))
    {
        Some(bad) => {
            let reason = format!("lien associé invalide : {bad}");
            Err(Error::content(slug, reason))
        }
        None => Ok(()),
    }
}

/// Échappe un texte pour le HTML et le XML, attributs compris.
pub fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

/// Refuse un texte vide, des caractères de contrôle ou une balise HTML.
pub(crate) fn check_text(file: &str, field: &str, text: &str) -> Result<()> {
    if text.trim().is_empty() {
        return Err(Error::content(file, format!("{field} est vide")));
    }
    if text.chars().any(char::is_control) {
        let reason = format!("{field} contient un caractère de contrôle");
        return Err(Error::content(file, reason));
    }
    let tag = text.split('<').skip(1).any(|rest| {
        rest.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
    });
    if tag {
        return Err(Error::content(file, format!("{field} contient du HTML")));
    }
    Ok(())
}

pub(crate) fn check_texts(file: &str, field: &str, texts: &[String]) -> Result<()> {
    if texts.is_empty() {
        return Err(Error::content(file, format!("{field} est vide")));
    }
    texts.iter().try_for_each(|t| check_text(file, field, t))
}

/// Vérifie une date `AAAA-MM-JJ` du calendrier grégorien.
pub fn is_valid_date(date: &str) -> bool {
    let bytes = date.as_bytes();
    let shape = bytes.len() == 10
        && bytes.iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        });
    if !shape {
        return false;
    }
    let number = |range: std::ops::Range<usize>| date[range].parse::<u32>().unwrap_or(0);
    let (year, month, day) = (number(0..4), number(5..7), number(8..10));
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    year > 0 && (1..=days).contains(&day)
}

pub(crate) fn check_date(file: &str, date: &str) -> Result<()> {
    if is_valid_date(date) {
        Ok(())
    } else {
        Err(Error::content(file, format!("date invalide : {date}")))
    }
}

pub(crate) fn check_slug(file: &str, slug: &str) -> Result<()> {
    if is_valid_slug(slug) {
        Ok(())
    } else {
        let reason = format!("identifiant invalide : {slug}");
        Err(Error::content(file, reason))
    }
}

pub(crate) fn parse_json<T: DeserializeOwned>(file: &str, json: &str) -> Result<T> {
    serde_json::from_str(json).map_err(|e| Error::content(file, e.to_string()))
}

pub(crate) fn read(path: &Path) -> Result<String> {
    std::fs::read_to_string(path).map_err(|e| Error::io(path, e))
}

/// Les entrées d'un dossier, triées. Les liens symboliques sont refusés : un
/// contenu ne peut pas venir d'ailleurs.
pub(crate) fn entries(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| Error::io(dir, e))? {
        let entry = entry.map_err(|e| Error::io(dir, e))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| Error::io(&path, e))?;
        if kind.is_symlink() {
            return Err(unexpected(&path));
        }
        found.push(path);
    }
    found.sort();
    Ok(found)
}

pub(crate) fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub(crate) fn unexpected(path: &Path) -> Error {
    Error::content(path.display().to_string(), "fichier non autorisé")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_checked() {
        for date in ["2024-02-29", "2025-12-31"] {
            assert!(is_valid_date(date), "{date}");
        }
        for date in [
            "2025-02-29",
            "2025-13-01",
            "2025-1-01",
            "25-01-01",
            "2025-04-31",
        ] {
            assert!(!is_valid_date(date), "{date}");
        }
    }

    #[test]
    fn html_in_plain_texts_is_refused() {
        for text in ["", "  ", "<script>x</script>", "a </p>", "a\u{0}b"] {
            assert!(check_text("f", "champ", text).is_err(), "{text:?}");
        }
        assert!(check_text("f", "champ", "a < b et R&D").is_ok());
    }

    #[test]
    fn missing_translations_fall_back() {
        let t = Translations {
            fr: None,
            en: Some("hello"),
            es: None,
        };
        assert_eq!(t.best(Locale::Es), Some((Locale::En, &"hello")));
        assert_eq!(t.exact(Locale::Es), None);
        assert_eq!(t.iter().count(), 1);
    }

    #[test]
    fn escapes_attributes() {
        assert_eq!(
            escape("<a b=\"c\">'&"),
            "&lt;a b=&quot;c&quot;&gt;&#39;&amp;"
        );
    }
}
