//! L'identité visuelle de RYVEX sur tout ce qui est publié.

mod common;

use portfolio_build::assets::files;
use portfolio_build::html::tags;
use portfolio_core::SiteConfig;

#[tokio::test]
async fn every_page_has_the_ryvex_identity() {
    let (out, report) = common::export("identity", SiteConfig::default()).await;
    let css = std::fs::read_to_string(out.join("site.css")).unwrap();
    for color in ["--bg: #f5f3ee", "--text: #121212", "--accent: #e4500e"] {
        assert!(css.contains(color), "{color}");
    }

    let mut pages = 0;
    for (name, path) in files(&out).unwrap() {
        // Les logos et les illustrations avaient le dégradé de l'ancienne identité.
        if name.ends_with(".svg") {
            let svg = std::fs::read_to_string(&path).unwrap();
            assert!(!svg.contains("linearGradient"), "{name}");
        }
        if !name.ends_with(".html") {
            continue;
        }
        pages += 1;
        let tags = tags(&std::fs::read_to_string(&path).unwrap());
        let has = |key: &str, value: &str, other: &str, start: &str| {
            tags.iter().any(|tag| {
                tag.attribute(key) == Some(value)
                    && tag.attribute(other).is_some_and(|v| v.starts_with(start))
            })
        };
        let stylesheet = "/PERSONAL-WEBSITE/site.css?v=";
        assert!(has("rel", "stylesheet", "href", stylesheet), "{name}");
        assert!(has("name", "theme-color", "content", "#f5f3ee"), "{name}");
    }
    // La racine et la 404 de GitHub Pages s'ajoutent aux pages des trois langues.
    assert!(pages > report.pages.len());
}
