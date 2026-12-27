//! Ce qui aide à se repérer : l'accueil complet, le pied de page, la page suivante, et
//! tous les projets.

mod common;

use portfolio_build::html::{Tag, tags};
use portfolio_build::project_root;
use portfolio_content::Content;
use portfolio_core::{Route, Section, SiteConfig};
use portfolio_i18n::Locale;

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

        // Aucune page ne mène à GitHub : une fiche mène au site du projet.
        assert!(!html.contains("github.com"), "{path}");
        if let Route::Project(slug) = &route {
            let project = content.projects.iter().find(|p| p.slug == *slug);
            if let Some(website) = &project.unwrap().website {
                assert!(body.contains(&format!("href=\"{website}\"")), "{path}");
            }
            // Chaque fiche montre toutes ses captures.
            for image in &project.unwrap().images {
                let (_, file) = image.file.best(locale).unwrap();
                let src = site.href(&format!("/assets/images/{file}"));
                assert!(body.contains(&format!("src=\"{src}\"")), "{path} : {file}");
            }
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
        // Chaque partie s'ouvre par son repère et une phrase.
        let html = read(&Route::Section(Section::Home).path(locale));
        assert_eq!(html.matches("class=\"intro\"").count(), 11);
        // L'accueil présente chaque projet, avec sa description.
        let main = html.split_once("<footer").unwrap().0;
        for project in &content.projects {
            let text = project.translations.exact(locale).unwrap();
            let name = format!(">{}</a>", project.name);
            assert!(main.contains(&name), "{}", project.name);
            // Les apostrophes sont écrites en entités.
            let first = text.description.split('\'').next().unwrap();
            assert!(main.contains(first), "{}", project.name);
        }
        for id in parts {
            let anchor = format!("#{id}");
            assert!(links(&home).contains(&anchor.as_str()), "{anchor}");
        }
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
