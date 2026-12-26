//! Ce qui aide à se repérer : l'accueil complet, le pied de page, la page suivante, et
//! ce que le site choisit de taire.

mod common;

use portfolio_build::html::{Tag, tags};
use portfolio_build::project_root;
use portfolio_content::Content;
use portfolio_core::{Route, Section, SiteConfig};
use portfolio_i18n::Locale;

/// Les projets dont le site ne parle pas.
const HIDDEN: [&str; 14] = [
    "runix",
    "brocoli",
    "keyforge",
    "nuage",
    "facile",
    "wisq",
    "orchestra",
    "arteon",
    "luma",
    "seriously",
    "ferroswift",
    "solidify",
    "adzero",
    "mxtorrent",
];

fn links(tags: &[Tag]) -> Vec<&str> {
    tags.iter()
        .filter(|tag| tag.name == "a")
        .filter_map(|tag| tag.attribute("href"))
        .collect()
}

#[tokio::test]
async fn nobody_gets_lost() {
    let site = SiteConfig::default();
    let (out, report) = common::export("orientation", site.clone()).await;
    let content = Content::load(&project_root().join("content")).unwrap();
    let read = |path: &str| {
        let file = out.join(path.trim_start_matches('/')).join("index.html");
        std::fs::read_to_string(file).unwrap()
    };
    for path in &report.pages {
        let html = read(path);
        let (locale, route) = Route::parse(path).unwrap();

        // Le pied de page mène à chaque section, à chaque projet et à chaque langue.
        let (body, footer) = html.split_once("<footer").unwrap();
        let footer = tags(&format!("<footer{footer}"));
        let footer = links(&footer);
        let sections = Section::ALL.map(Route::Section);
        let projects = content.projects.iter();
        let projects = projects.map(|p| Route::Project(p.slug.clone()));
        for target in sections.into_iter().chain(projects) {
            let link = site.href(&target.path(locale));
            assert!(footer.contains(&link.as_str()), "{path} : {link}");
        }
        for locale in Locale::ALL {
            let link = site.href(&route.path(locale));
            assert!(footer.contains(&link.as_str()), "{path} : {link}");
        }

        // Chaque page propose la suite, sauf l'accueil, qui a son sommaire.
        let next = body.contains("class=\"container next\"");
        let alone = matches!(
            route,
            Route::Section(Section::Home) | Route::Offline | Route::NotFound
        );
        assert_eq!(next, !alone, "{path}");
    }

    for locale in Locale::ALL {
        let home = tags(&read(&Route::Section(Section::Home).path(locale)));
        let parts: Vec<&str> = home
            .iter()
            .filter(|tag| tag.attribute("class") == Some("block"))
            .map(|tag| tag.attribute("id").unwrap())
            .collect();
        assert_eq!(parts.len(), 11);
        for id in parts {
            let anchor = format!("#{id}");
            assert!(links(&home).contains(&anchor.as_str()), "{anchor}");
        }
    }
}

/// Le nom d'un projet à taire, écrit en entier dans un contenu publié.
#[test]
fn some_projects_are_never_mentioned() {
    let content = Content::load(&project_root().join("content")).unwrap();
    let mut texts = format!("{:?} {:?}", content.projects, content.technologies);
    for article in &content.articles {
        texts.push_str(&format!("{article:?}"));
    }
    let texts = texts.to_lowercase();
    for word in texts.split(|c: char| !c.is_alphanumeric()) {
        assert!(!HIDDEN.contains(&word), "{word}");
    }
}

#[test]
fn projects_and_career_are_not_numbered_steps() {
    let content = Content::load(&project_root().join("content")).unwrap();
    let texts = format!("{:?}", content.projects).to_lowercase();
    for word in ["étape", "etapa", "last step"] {
        assert!(!texts.contains(word), "{word}");
    }
    let css = std::fs::read_to_string(project_root().join("styles/components.css")).unwrap();
    assert!(!css.contains("counter("));
}
