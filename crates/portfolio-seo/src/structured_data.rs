//! Les données structurées JSON-LD, limitées aux informations visibles.

use portfolio_content::Content;
use portfolio_core::config::SITE_NAME;
use portfolio_core::{Route, Section, SiteConfig};
use portfolio_i18n::Locale;
use serde_json::{Value, json};

use crate::canonical::canonical_path;
use crate::metadata::page_meta;

/// Le graphe JSON-LD d'une page. `<` est échappé : le texte ne peut pas fermer
/// l'élément `<script>` qui le contient.
pub fn graph(site: &SiteConfig, content: &Content, route: &Route, locale: Locale) -> String {
    let person_id = format!("{}#person", site.absolute("/"));
    let website_id = format!("{}#website", site.absolute("/"));
    let url = site.absolute(&canonical_path(content, route, locale));
    let mut nodes = Vec::new();

    if matches!(route, Route::Section(Section::Home | Section::About)) {
        nodes.push(person(content, locale, &person_id));
    }
    match route {
        Route::Section(Section::Home) => nodes.push(json!({
            "@type": "WebSite",
            "@id": website_id,
            "name": SITE_NAME,
            "url": site.absolute("/"),
            "inLanguage": Locale::ALL.map(Locale::code),
            "publisher": { "@id": person_id },
        })),
        Route::Section(Section::About) => nodes.push(json!({
            "@type": "ProfilePage",
            "url": url,
            "inLanguage": locale.code(),
            "mainEntity": { "@id": person_id },
        })),
        Route::Project(slug) => nodes.extend(project(content, slug, locale, &url)),
        Route::Article(slug) => nodes.extend(article(content, slug, locale, &url)),
        _ => {}
    }
    nodes.extend(breadcrumb(site, content, route, locale));
    json!({ "@context": "https://schema.org", "@graph": nodes })
        .to_string()
        .replace('<', "\\u003c")
}

fn person(content: &Content, locale: Locale, id: &str) -> Value {
    let profile = &content.profile;
    let links: Vec<&str> = profile.links.iter().map(|l| l.url.as_str()).collect();
    let mut person = json!({
        "@type": "Person",
        "@id": id,
        "name": profile.name,
        "sameAs": links,
    });
    if let Some((_, text)) = profile.translations.best(locale) {
        person["jobTitle"] = json!(text.role);
    }
    person
}

fn project(content: &Content, slug: &str, locale: Locale, url: &str) -> Option<Value> {
    let project = content.project(slug)?;
    let (shown, text) = project.translations.best(locale)?;
    let mut node = json!({
        "@type": "SoftwareApplication",
        "name": project.name,
        "description": text.description,
        "applicationCategory": "DeveloperApplication",
        "url": url,
        "inLanguage": shown.code(),
        "author": { "@type": "Person", "name": content.profile.name },
    });
    let links: Vec<&String> = [&project.repository, &project.website]
        .into_iter()
        .flatten()
        .collect();
    if !links.is_empty() {
        node["sameAs"] = json!(links);
    }
    Some(node)
}

fn article(content: &Content, slug: &str, locale: Locale, url: &str) -> Option<Value> {
    let article = content.article(slug)?;
    let (shown, text) = article.meta.translations.best(locale)?;
    let published = &article.meta.published;
    Some(json!({
        "@type": "Article",
        "headline": text.title,
        "description": text.description,
        "datePublished": published,
        "dateModified": article.meta.updated.as_ref().unwrap_or(published),
        "keywords": text.tags,
        "url": url,
        "inLanguage": shown.code(),
        "author": { "@type": "Person", "name": content.profile.name },
    }))
}

/// Les étapes du fil d'Ariane : le nom et le chemin de chaque page parente, puis
/// la page elle-même. Vide sur l'accueil.
pub fn trail(content: &Content, route: &Route, locale: Locale) -> Vec<(String, String)> {
    let parents = match route {
        Route::Section(Section::Home) => return Vec::new(),
        Route::Project(_) => vec![Section::Home, Section::Projects],
        Route::Article(_) => vec![Section::Home, Section::Journal],
        _ => vec![Section::Home],
    };
    parents
        .into_iter()
        .map(Route::Section)
        .chain([route.clone()])
        .filter_map(|r| Some((page_meta(content, &r, locale)?.name, r.path(locale))))
        .collect()
}

fn breadcrumb(
    site: &SiteConfig,
    content: &Content,
    route: &Route,
    locale: Locale,
) -> Option<Value> {
    let trail = trail(content, route, locale);
    if trail.is_empty() {
        return None;
    }
    let items: Vec<Value> = trail
        .into_iter()
        .zip(1..)
        .map(|((name, path), position)| {
            json!({
                "@type": "ListItem",
                "position": position,
                "name": name,
                "item": site.absolute(&path),
            })
        })
        .collect();
    Some(json!({ "@type": "BreadcrumbList", "itemListElement": items }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::content;

    fn types(content: &Content, route: Route) -> Vec<String> {
        let json = graph(&SiteConfig::default(), content, &route, Locale::Fr);
        let value: Value = serde_json::from_str(&json).unwrap();
        let nodes = value["@graph"].as_array().unwrap();
        nodes
            .iter()
            .map(|n| n["@type"].as_str().unwrap().to_owned())
            .collect()
    }

    #[test]
    fn each_page_has_its_types() {
        let content = content();
        for (route, expected) in [
            (Route::Section(Section::Home), vec!["Person", "WebSite"]),
            (
                Route::Section(Section::About),
                vec!["Person", "ProfilePage", "BreadcrumbList"],
            ),
            (
                Route::Project("demo".into()),
                vec!["SoftwareApplication", "BreadcrumbList"],
            ),
            (
                Route::Article("note".into()),
                vec!["Article", "BreadcrumbList"],
            ),
        ] {
            assert_eq!(types(&content, route), expected);
        }
    }

    #[test]
    fn a_text_cannot_close_the_script() {
        let mut content = content();
        content.projects[0].name = "</script><script>alert(1)".to_owned();
        let route = Route::Project("demo".into());
        let json = graph(&SiteConfig::default(), &content, &route, Locale::Fr);
        assert!(!json.contains('<'), "{json}");
        assert!(serde_json::from_str::<Value>(&json).is_ok());
    }
}
