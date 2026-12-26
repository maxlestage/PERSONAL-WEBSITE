//! Le référencement du site, entièrement généré en Rust.

#![forbid(unsafe_code)]

pub mod canonical;
pub mod feed;
pub mod metadata;
pub mod robots;
pub mod sitemap;
pub mod structured_data;

pub use canonical::{available_locales, indexable_routes};
pub use metadata::{PageMeta, page_meta, seo};

#[cfg(test)]
pub(crate) mod fixture {
    use portfolio_content::{Content, Cv, Translations, articles, profile, projects};

    /// Un contenu minimal : un projet en français, un article en français et en anglais.
    pub fn content() -> Content {
        let profile = r#"{
            "name": "Maxime Lestage",
            "links": [{ "label": "GitHub", "url": "https://github.com/maxlestage" }],
            "translations": { "fr": {
                "role": "Ingénieur R&D", "intro": ["a"], "approach": ["b"],
                "philosophy": ["c"], "goals": ["d"]
            } }
        }"#;
        let project = r#"{
            "slug": "demo", "name": "DEMO", "tagline": "Demo", "category": "compiler",
            "status": "development", "technologies": ["Rust"], "order": 1,
            "featured": true, "logo": "demo.svg",
            "translations": { "fr": {
                "description": "Un projet.", "tags": ["a"], "story": ["b"], "problem": "c",
                "goals": ["d"], "architecture": ["e"], "features": ["f"]
            } }
        }"#;
        let article = r#"{
            "published": "2026-01-02",
            "translations": {
                "fr": { "title": "R&D", "description": "b", "category": "c", "tags": ["d"] },
                "en": { "title": "R&D", "description": "b", "category": "c", "tags": ["d"] }
            }
        }"#;
        let bodies = Translations {
            fr: Some("Texte.".to_owned()),
            en: Some("Text.".to_owned()),
            es: None,
        };
        Content {
            profile: profile::parse("profile.json", profile).unwrap(),
            cv: Cv::default(),
            projects: vec![projects::parse("demo.json", project).unwrap()],
            articles: vec![articles::parse("note", article, bodies).unwrap()],
            technologies: Vec::new(),
            timeline: Vec::new(),
        }
    }
}
