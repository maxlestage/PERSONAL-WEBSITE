//! La validation de l'export : liens, structure, accessibilité et poids.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use portfolio_core::{Error, Result, SiteConfig, check_external_url};

use crate::assets::files;
use crate::html::{Tag, tags};
use crate::report::{Weights, weights};

/// Les objectifs de poids, compressés.
pub const MAX_JS: usize = 100 * 1024;
pub const MAX_CSS: usize = 60 * 1024;

/// Vérifie tout l'export et rend son poids. Tous les problèmes sont listés.
pub fn validate(out: &Path, site: &SiteConfig) -> Result<Weights> {
    let mut names = BTreeSet::new();
    let mut pages = BTreeMap::new();
    for (name, path) in files(out)? {
        if name.ends_with(".html") {
            let html = std::fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?;
            pages.insert(name.clone(), tags(&html));
        }
        names.insert(name);
    }
    let mut problems = Vec::new();
    for (name, tags) in &pages {
        let found = structure(tags)
            .into_iter()
            .chain(links(name, tags, site, &names, &pages));
        problems.extend(found.map(|problem| format!("{name} : {problem}")));
    }
    let weights = weights(out)?;
    for (label, size, max) in [
        ("JavaScript", weights.js, MAX_JS),
        ("CSS", weights.css, MAX_CSS),
    ] {
        if size > max {
            problems.push(format!("{label} : {size} octets compressés, maximum {max}"));
        }
    }
    if problems.is_empty() {
        Ok(weights)
    } else {
        Err(Error::Validation(problems))
    }
}

/// Les règles valables pour chaque page, sans regarder les autres fichiers.
pub fn structure(tags: &[Tag]) -> Vec<String> {
    let mut problems = Vec::new();
    let mut need = |ok: bool, problem: &str| {
        if !ok {
            problems.push(problem.to_owned());
        }
    };
    let named = |name: &'static str| tags.iter().filter(move |t| t.name == name);
    let meta = |name: &str| {
        named("meta").any(|t| {
            t.attribute("name") == Some(name)
                && t.attribute("content").is_some_and(|c| !c.is_empty())
        })
    };
    need(
        named("html").any(|t| matches!(t.attribute("lang"), Some("fr" | "en" | "es"))),
        "attribut lang absent",
    );
    need(named("title").count() >= 1, "title absent");
    need(meta("description"), "description absente");
    need(meta("viewport"), "viewport absent");
    need(
        named("meta").any(|t| {
            t.attribute("http-equiv")
                .is_some_and(|v| v.eq_ignore_ascii_case("content-security-policy"))
        }),
        "CSP absente",
    );
    need(named("main").count() == 1, "il faut un seul main");
    need(named("h1").count() == 1, "il faut un seul h1");

    let mut level = 0;
    for tag in tags {
        if let Some(next) = heading_level(&tag.name) {
            need(next <= level + 1, "niveau de titre sauté");
            level = next;
        }
    }
    let mut ids = BTreeSet::new();
    for id in tags.iter().filter_map(|t| t.attribute("id")) {
        need(ids.insert(id), &format!("id en double : {id}"));
    }
    let labels: BTreeSet<&str> = named("label").filter_map(|t| t.attribute("for")).collect();
    for tag in tags {
        match tag.name.as_str() {
            "img" => need(tag.attribute("alt").is_some(), "image sans alt"),
            "input" | "select" | "textarea" => need(
                tag.attribute("aria-label").is_some()
                    || tag.attribute("id").is_some_and(|id| labels.contains(id)),
                "champ sans label",
            ),
            "script" if tag.attribute("type") == Some("application/ld+json") => need(
                serde_json::from_str::<serde_json::Value>(&tag.raw).is_ok(),
                "JSON-LD invalide",
            ),
            _ => {}
        }
        // Un gestionnaire en ligne serait bloqué par la CSP.
        need(
            !tag.attributes.iter().any(|(n, _)| n.starts_with("on")),
            "gestionnaire d'événement en ligne",
        );
    }
    problems
}

fn heading_level(name: &str) -> Option<u8> {
    match name.as_bytes() {
        [b'h', level @ b'1'..=b'6'] => Some(level - b'0'),
        _ => None,
    }
}

/// Vérifie chaque adresse d'une page : protocole, chemin de base, fichier, ancre.
fn links(
    page: &str,
    tags: &[Tag],
    site: &SiteConfig,
    names: &BTreeSet<String>,
    pages: &BTreeMap<String, Vec<Tag>>,
) -> Vec<String> {
    let origin = site.absolute("/");
    let base = site.href("/");
    let mut problems = Vec::new();
    for tag in tags {
        for attribute in ["href", "src", "data-index"] {
            let Some(url) = tag.attribute(attribute) else {
                continue;
            };
            let (address, anchor) = url.split_once('#').unwrap_or((url, ""));
            let address = address.split_once('?').map_or(address, |(path, _)| path);
            let file = if address.is_empty() {
                page.to_owned()
            } else if let Some(path) = address
                .strip_prefix(&origin)
                .or_else(|| address.strip_prefix(&base))
            {
                target(&decode(path))
            } else {
                if check_external_url(url).is_err() {
                    problems.push(format!("adresse refusée : {url}"));
                }
                continue;
            };
            if !names.contains(&file) {
                problems.push(format!("lien cassé : {url}"));
                continue;
            }
            let anchor = decode(anchor);
            let has_anchor = |tag: &Tag| tag.attribute("id") == Some(anchor.as_str());
            let found = match pages.get(&file) {
                Some(tags) => anchor.is_empty() || tags.iter().any(has_anchor),
                None => true,
            };
            if !found {
                problems.push(format!("ancre absente : {url}"));
            }
        }
    }
    problems
}

/// Le fichier servi pour un chemin : `fr/` donne `fr/index.html`.
fn target(path: &str) -> String {
    if path.is_empty() || path.ends_with('/') {
        format!("{path}index.html")
    } else {
        path.to_owned()
    }
}

/// Décode les séquences `%XX`.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| {
            bytes
                .get(at)
                .and_then(|b| char::from(*b).to_digit(16))
                .map(|d| d as u8)
        };
        match (bytes[i], hex(i + 1), hex(i + 2)) {
            (b'%', Some(high), Some(low)) => {
                out.push(high * 16 + low);
                i += 3;
            }
            (byte, ..) => {
                out.push(byte);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAGE: &str = "<html lang=\"fr\"><head><title>x</title>\
        <meta name=\"description\" content=\"x\"><meta name=\"viewport\" content=\"x\">\
        <meta http-equiv=\"Content-Security-Policy\" content=\"x\"></head>\
        <body><main><h1 id=\"été\">x</h1></main></body></html>";

    fn check(body: &str) -> Vec<String> {
        let html = PAGE.replace("</main>", &format!("{body}</main>"));
        let tags = tags(&html);
        let names = BTreeSet::from(["index.html".to_owned(), "fr/index.html".to_owned()]);
        let pages = BTreeMap::from([("index.html".to_owned(), tags.clone())]);
        let mut problems = structure(&tags);
        let site = SiteConfig::default();
        problems.extend(links("index.html", &tags, &site, &names, &pages));
        problems
    }

    #[test]
    fn a_correct_page_has_no_problem() {
        for body in [
            "",
            "<a href=\"/PERSONAL-WEBSITE/fr/?v=1\">x</a>",
            "<a href=\"https://maxlestage.github.io/PERSONAL-WEBSITE/fr/\">x</a>",
            "<a href=\"#%C3%A9t%C3%A9\">x</a><a href=\"mailto:a@example.com\">x</a>",
            "<label for=\"q\">x</label><input id=\"q\"><h2>x</h2><img alt=\"\">",
        ] {
            assert_eq!(check(body), Vec::<String>::new(), "{body}");
        }
    }

    #[test]
    fn each_mistake_is_found() {
        for body in [
            "<a href=\"/fr/\">hors du chemin de base</a>",
            "<a href=\"/PERSONAL-WEBSITE/absent/\">x</a>",
            "<a href=\"#absent\">x</a>",
            "<a href=\"javascript:alert(1)\">x</a>",
            "<img src=\"/PERSONAL-WEBSITE/fr/\">",
            "<input id=\"q\">",
            "<h3>x</h3>",
            "<h1>x</h1>",
            "<p id=\"été\">x</p>",
            "<p onclick=\"x()\">x</p>",
            "<script type=\"application/ld+json\">{</script>",
        ] {
            assert_eq!(check(body).len(), 1, "{body} : {:?}", check(body));
        }
    }
}
