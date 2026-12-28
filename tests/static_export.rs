//! L'export complet : fichiers, chemin de base, service worker et validation.

mod common;

use portfolio_build::exporter::BUNDLE;
use portfolio_build::validator::validate;
use portfolio_build::{html::tags, project_root};
use portfolio_core::{Error, SiteConfig};
use serde_json::Value;

#[tokio::test]
async fn the_export_is_complete_and_a_broken_link_is_found() {
    let site = SiteConfig::default();
    let (out, report) = common::export("static-export", site.clone()).await;
    for name in [
        ".nojekyll",
        "index.html",
        "404.html",
        "site.css",
        "site.js",
        "motion.js",
        "sw.js",
        "projects.json",
        "site.webmanifest",
        "robots.txt",
        "sitemap.xml",
        "sitemap-fr.xml",
        "sitemap-en.xml",
        "sitemap-es.xml",
        "favicon.svg",
        "assets/icons/icon-192.png",
        "assets/icons/icon-512.png",
        "assets/icons/apple-touch-icon.png",
        "assets/images/ssa.svg",
    ] {
        assert!(out.join(name).is_file(), "{name}");
    }
    assert!(out.with_extension("report.json").is_file());
    assert!(report.weights.css > 0 && report.weights.js > 0);

    let read = |name: &str| std::fs::read_to_string(out.join(name)).unwrap();
    let catalog: Value = serde_json::from_str(&read("projects.json")).unwrap();
    assert_eq!(catalog.as_array().unwrap().len(), 21);
    let manifest: Value = serde_json::from_str(&read("site.webmanifest")).unwrap();
    assert_eq!(manifest["start_url"], "/PERSONAL-WEBSITE/");
    let worker = read("sw.js");
    assert!(!worker.contains("{{config}}"));
    assert!(worker.contains("/PERSONAL-WEBSITE/fr/hors-ligne/"));

    // Le bundle est construit par la CI avant les tests.
    if project_root().join(BUNDLE).is_dir() {
        assert!(out.join("pkg/portfolio_ui.js").is_file());
        assert!(out.join("pkg/portfolio_ui_bg.wasm").is_file());
    }

    // Une page retirée après coup laisse des liens cassés : la validation échoue.
    std::fs::remove_file(out.join("fr/projets/ryvex/index.html")).unwrap();
    assert!(matches!(validate(&out, &site), Err(Error::Validation(_))));
}

#[tokio::test]
async fn another_base_path_moves_every_address() {
    let site = SiteConfig::new("https://example.com", "/autre/").unwrap();
    let (out, report) = common::export("base-path", site).await;
    assert_eq!(report.base_path, "/autre/");
    for path in &report.pages {
        let file = out.join(path.trim_start_matches('/')).join("index.html");
        for tag in tags(&std::fs::read_to_string(file).unwrap()) {
            for name in ["href", "src", "data-index", "data-base"] {
                let Some(url) = tag.attribute(name) else {
                    continue;
                };
                let local = url.starts_with('/');
                assert!(!local || url.starts_with("/autre/"), "{path} : {url}");
            }
        }
    }
}
