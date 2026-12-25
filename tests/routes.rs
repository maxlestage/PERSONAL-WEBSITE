//! Toutes les pages déclarées répondent, et une page absente arrête la génération.

mod common;

use std::sync::Arc;

use portfolio_build::crawler::{crawl, required_routes};
use portfolio_build::project_root;
use portfolio_build::server::Site;
use portfolio_content::Content;
use portfolio_core::{Error, Route, Section, SiteConfig};
use portfolio_i18n::Locale;

fn content() -> Content {
    Content::load(&project_root().join("content")).unwrap()
}

#[test]
fn sections_projects_and_articles_are_required() {
    let content = content();
    let routes = required_routes(&content);
    for section in Section::ALL {
        assert!(routes.contains(&Route::Section(section)), "{section:?}");
    }
    for project in &content.projects {
        assert!(routes.contains(&Route::Project(project.slug.clone())));
    }
    for article in &content.articles {
        assert!(routes.contains(&Route::Article(article.slug.clone())));
    }
}

#[tokio::test]
async fn every_page_is_exported_in_three_languages() {
    let (out, report) = common::export("routes", SiteConfig::default()).await;
    let routes = required_routes(&content());
    assert_eq!(report.pages.len(), routes.len() * Locale::ALL.len());
    for route in &routes {
        for locale in Locale::ALL {
            let path = route.path(locale);
            assert!(report.pages.contains(&path), "{path}");
            let file = out.join(path.trim_start_matches('/')).join("index.html");
            let html = std::fs::read_to_string(&file).unwrap();
            let lang = format!("lang=\"{}\"", locale.code());
            assert!(html.contains(&lang), "{path}");
        }
    }
}

#[tokio::test]
async fn a_missing_required_page_stops_the_export() {
    let site = Arc::new(Site {
        config: SiteConfig::default(),
        content: content(),
        repositories: Default::default(),
        version: "test".to_owned(),
    });
    let result = crawl(site, &[Route::Project("absent".to_owned())]).await;
    assert!(matches!(result, Err(Error::RequiredPage { .. })));
}
