//! Le catalogue des projets : un fichier JSON par projet dans `content/projects/`.

use std::path::Path;

use portfolio_core::{Error, Result, check_external_url, is_valid_slug};
use serde::{Deserialize, Serialize};

use crate::{
    Translations, check_date, check_slug, check_text, check_texts, entries, file_name, parse_json,
    read, unexpected,
};

/// La famille d'un projet, dans l'ordre des textes `categories`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectCategory {
    Compiler,
    Framework,
    PackageManager,
    Platform,
    DeveloperTools,
    Language,
    Database,
    Security,
    Application,
}

impl ProjectCategory {
    pub const ALL: [ProjectCategory; 9] = [
        ProjectCategory::Compiler,
        ProjectCategory::Framework,
        ProjectCategory::PackageManager,
        ProjectCategory::Platform,
        ProjectCategory::DeveloperTools,
        ProjectCategory::Language,
        ProjectCategory::Database,
        ProjectCategory::Security,
        ProjectCategory::Application,
    ];

    /// L'identifiant utilisé dans les données et les filtres.
    pub fn key(self) -> &'static str {
        match self {
            ProjectCategory::Compiler => "compiler",
            ProjectCategory::Framework => "framework",
            ProjectCategory::PackageManager => "package-manager",
            ProjectCategory::Platform => "platform",
            ProjectCategory::DeveloperTools => "developer-tools",
            ProjectCategory::Language => "language",
            ProjectCategory::Database => "database",
            ProjectCategory::Security => "security",
            ProjectCategory::Application => "application",
        }
    }
}

/// L'état d'un projet, dans l'ordre des textes `statuses`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProjectStatus {
    Prototype,
    Development,
    Active,
    Maintenance,
    Archived,
}

impl ProjectStatus {
    pub const ALL: [ProjectStatus; 5] = [
        ProjectStatus::Prototype,
        ProjectStatus::Development,
        ProjectStatus::Active,
        ProjectStatus::Maintenance,
        ProjectStatus::Archived,
    ];

    /// L'identifiant utilisé dans les données et les filtres.
    pub fn key(self) -> &'static str {
        match self {
            ProjectStatus::Prototype => "prototype",
            ProjectStatus::Development => "development",
            ProjectStatus::Active => "active",
            ProjectStatus::Maintenance => "maintenance",
            ProjectStatus::Archived => "archived",
        }
    }
}

/// Un projet du catalogue.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub slug: String,
    pub name: String,
    /// Le sous-titre de la carte d'accueil, commun aux trois langues.
    pub tagline: String,
    pub category: ProjectCategory,
    pub status: ProjectStatus,
    pub technologies: Vec<String>,
    /// La place dans la sélection éditoriale (la plus petite d'abord).
    pub order: u32,
    pub featured: bool,
    /// Un fichier de `assets/logos/`.
    pub logo: String,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub website: Option<String>,
    #[serde(default)]
    pub documentation: Option<String>,
    /// Date renseignée à la main ; les données GitHub vérifiées la complètent.
    #[serde(default)]
    pub updated: Option<String>,
    #[serde(default)]
    pub related: Vec<String>,
    #[serde(default)]
    pub images: Vec<ProjectImage>,
    pub translations: Translations<ProjectText>,
}

/// Une capture ou une illustration de `assets/images/`.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectImage {
    /// Le fichier de chaque langue : une capture montre le site dans sa langue.
    pub file: Translations<String>,
    pub width: u32,
    pub height: u32,
    pub alt: Translations<String>,
}

/// Les textes d'un projet dans une langue.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectText {
    /// La description courte.
    pub description: String,
    pub tags: Vec<String>,
    /// L'histoire du projet, paragraphe par paragraphe.
    pub story: Vec<String>,
    pub problem: String,
    pub goals: Vec<String>,
    pub architecture: Vec<String>,
    pub features: Vec<String>,
}

/// Lit un projet et valide tous ses champs.
pub fn parse(file: &str, json: &str) -> Result<Project> {
    let project: Project = parse_json(file, json)?;
    check_slug(file, &project.slug)?;
    check_text(file, "name", &project.name)?;
    check_text(file, "tagline", &project.tagline)?;
    check_texts(file, "technologies", &project.technologies)?;
    check_asset(file, &project.logo, &["svg"])?;
    for url in [
        &project.repository,
        &project.website,
        &project.documentation,
    ]
    .into_iter()
    .flatten()
    {
        check_external_url(url)?;
    }
    if let Some(date) = &project.updated {
        check_date(file, date)?;
    }
    for image in &project.images {
        if image.file.iter().next().is_none() {
            return Err(Error::content(file, "image sans fichier"));
        }
        for (_, name) in image.file.iter() {
            check_asset(file, name, &["webp", "avif", "svg", "png"])?;
        }
        if image.width == 0 || image.height == 0 {
            return Err(Error::content(file, "image sans dimensions"));
        }
        if image.alt.iter().next().is_none() {
            return Err(Error::content(file, "image sans texte alternatif"));
        }
        for (_, alt) in image.alt.iter() {
            check_text(file, "alt", alt)?;
        }
    }
    if project.translations.iter().next().is_none() {
        return Err(Error::content(file, "aucune traduction"));
    }
    for (_, text) in project.translations.iter() {
        check_text(file, "description", &text.description)?;
        check_text(file, "problem", &text.problem)?;
        check_texts(file, "tags", &text.tags)?;
        check_texts(file, "story", &text.story)?;
        check_texts(file, "goals", &text.goals)?;
        check_texts(file, "architecture", &text.architecture)?;
        check_texts(file, "features", &text.features)?;
    }
    Ok(project)
}

/// Un nom de fichier simple, sans dossier, avec une extension permise.
pub(crate) fn check_asset(file: &str, name: &str, extensions: &[&str]) -> Result<()> {
    let valid = name
        .rsplit_once('.')
        .is_some_and(|(stem, extension)| is_valid_slug(stem) && extensions.contains(&extension));
    if valid {
        Ok(())
    } else {
        Err(Error::content(file, format!("ressource refusée : {name}")))
    }
}

/// Lit tous les projets de `dir`, les projets mis en avant d'abord.
pub(crate) fn load(dir: &Path) -> Result<Vec<Project>> {
    let mut projects = Vec::new();
    for path in entries(dir)? {
        let name = file_name(&path);
        let Some(stem) = name.strip_suffix(".json") else {
            return Err(unexpected(&path));
        };
        let project = parse(&name, &read(&path)?)?;
        // Le nom du fichier est l'identifiant : deux projets ne peuvent pas le partager.
        if project.slug != stem {
            let reason = format!("l'identifiant {} diffère du nom du fichier", project.slug);
            return Err(Error::content(name, reason));
        }
        projects.push(project);
    }
    if projects.is_empty() {
        return Err(Error::content(dir.display().to_string(), "aucun projet"));
    }
    projects.sort_by_key(|p| (!p.featured, p.order, p.name.clone()));
    Ok(projects)
}

#[cfg(test)]
mod tests {
    use super::*;
    use portfolio_i18n::Locale;

    const VALID: &str = r#"{
        "slug": "demo",
        "name": "DEMO",
        "tagline": "Demo project",
        "category": "package-manager",
        "status": "development",
        "technologies": ["Rust"],
        "order": 1,
        "featured": true,
        "logo": "demo.svg",
        "repository": "https://github.com/maxlestage/demo",
        "translations": {
            "fr": {
                "description": "Une description.",
                "tags": ["Outil"],
                "story": ["Une histoire."],
                "problem": "Un problème.",
                "goals": ["Un objectif."],
                "architecture": ["Une couche."],
                "features": ["Une fonction."]
            }
        }
    }"#;

    #[test]
    fn a_valid_project_is_read() {
        let project = parse("demo.json", VALID).unwrap();
        assert_eq!(project.category, ProjectCategory::PackageManager);
        assert_eq!(project.status, ProjectStatus::Development);
        assert!(project.translations.exact(Locale::En).is_none());
        let (shown, _) = project.translations.best(Locale::En).unwrap();
        assert_eq!(shown, Locale::Fr);
    }

    #[test]
    fn dangerous_or_invalid_fields_are_refused() {
        for (from, to) in [
            ("https://github.com/maxlestage/demo", "javascript:alert(1)"),
            ("Une description.", "<script>alert(1)</script>"),
            ("Une histoire.", "<img src=x onerror=alert(1)>"),
            ("demo.svg", "../demo.svg"),
            ("demo.svg", "demo.exe"),
            ("\"slug\": \"demo\"", "\"slug\": \"../demo\""),
            ("\"development\"", "\"unknown\""),
            ("\"order\": 1", "\"order\": 1, \"stars\": 9000"),
            ("[\"Un objectif.\"]", "[]"),
        ] {
            let json = VALID.replace(from, to);
            assert_ne!(json, VALID, "{from}");
            assert!(parse("demo.json", &json).is_err(), "{to}");
        }
    }

    #[test]
    fn keys_match_the_data_files() {
        for category in ProjectCategory::ALL {
            let json = serde_json::to_string(&category).unwrap();
            assert_eq!(json, format!("\"{}\"", category.key()));
        }
        for status in ProjectStatus::ALL {
            let json = serde_json::to_string(&status).unwrap();
            assert_eq!(json, format!("\"{}\"", status.key()));
        }
    }
}
