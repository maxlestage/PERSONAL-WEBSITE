//! Les métadonnées, les données structurées, les sitemaps et les flux publiés.

mod common;

use std::collections::BTreeSet;
use std::path::Path;

use portfolio_build::html::{Tag, tags};
use portfolio_build::project_root;
use portfolio_content::Content;
use portfolio_core::{Route, SiteConfig};
use portfolio_i18n::Locale;
use portfolio_seo::{feed, indexable_routes, sitemap};
use serde_json::Value;

fn read(out: &Path, path: &str) -> String {
    let file = out.join(path.trim_start_matches('/'));
    std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{} : {e}", file.display()))
}

fn links<'a>(tags: &'a [Tag], rel: &str) -> Vec<&'a Tag> {
    tags.iter()
        .filter(|t| t.name == "link" && t.attribute("rel") == Some(rel))
        .collect()
}

fn has_meta(tags: &[Tag], name: &str) -> bool {
    tags.iter().any(|t| {
        t.name == "meta"
            && (t.attribute("property") == Some(name) || t.attribute("name") == Some(name))
            && t.attribute("content").is_some_and(|c| !c.is_empty())
    })
}

/// Tous les `@type` d'un document JSON-LD.
fn types(value: &Value, found: &mut BTreeSet<String>) {
    match value {
        Value::Object(map) => {
            if let Some(Value::String(kind)) = map.get("@type") {
                found.insert(kind.clone());
            }
            map.values().for_each(|v| types(v, found));
        }
        Value::Array(items) => items.iter().for_each(|v| types(v, found)),
        _ => {}
    }
}

#[tokio::test]
async fn the_published_site_is_ready_for_search_engines() {
    let site = SiteConfig::default();
    let (out, _) = common::export("seo", site.clone()).await;
    let content = Content::load(&project_root().join("content")).unwrap();
    let routes = indexable_routes(&content);
    let mut found = BTreeSet::new();

    for route in &routes {
        for locale in Locale::ALL {
            let path = route.path(locale);
            let tags = tags(&read(&out, &format!("{path}index.html")));

            let canonical = links(&tags, "canonical");
            assert_eq!(canonical.len(), 1, "{path}");
            let expected = site.absolute(&path);
            assert_eq!(canonical[0].attribute("href"), Some(expected.as_str()));

            let languages: BTreeSet<&str> = links(&tags, "alternate")
                .into_iter()
                .filter_map(|t| t.attribute("hreflang"))
                .collect();
            for code in ["fr", "en", "es"] {
                assert!(languages.contains(code), "{path} : hreflang {code}");
            }
            for name in ["description", "og:title", "og:image", "twitter:card"] {
                assert!(has_meta(&tags, name), "{path} : {name}");
            }
            for tag in &tags {
                if tag.attribute("type") == Some("application/ld+json") {
                    let json = serde_json::from_str(&tag.raw).unwrap();
                    types(&json, &mut found);
                }
            }
        }
    }
    for kind in [
        "Person",
        "WebSite",
        "ProfilePage",
        "SoftwareApplication",
        "Article",
        "BreadcrumbList",
    ] {
        assert!(found.contains(kind), "{kind} absent de {found:?}");
    }

    let index = read(&out, "sitemap.xml");
    assert!(read(&out, "robots.txt").contains(&site.absolute("/sitemap.xml")));
    for locale in Locale::ALL {
        assert!(index.contains(&site.absolute(&sitemap::path(locale))));
        let map = read(&out, &sitemap::path(locale));
        for route in &routes {
            assert!(map.contains(&site.absolute(&route.path(locale))));
        }
        for route in [Route::Offline, Route::NotFound] {
            assert!(!map.contains(&site.absolute(&route.path(locale))));
        }
        let rss = read(&out, &feed::path(locale));
        for article in &content.articles {
            let path = Route::Article(article.slug.clone()).path(locale);
            assert!(rss.contains(&site.absolute(&path)), "{path}");
        }
    }
}
