//! Les sitemaps : un index et un fichier par langue.

use portfolio_content::{Content, escape};
use portfolio_core::{Route, SiteConfig};
use portfolio_i18n::Locale;

use crate::canonical::{alternates, available_locales, indexable_routes};

const HEADER: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n";

/// Le chemin du sitemap d'une langue.
pub fn path(locale: Locale) -> String {
    format!("/sitemap-{}.xml", locale.code())
}

/// `sitemap.xml` : l'index des sitemaps de chaque langue.
pub fn index(site: &SiteConfig) -> String {
    let mut xml = format!(
        "{HEADER}<sitemapindex xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n"
    );
    for locale in Locale::ALL {
        let url = escape(&site.absolute(&path(locale)));
        xml.push_str(&format!("<sitemap><loc>{url}</loc></sitemap>\n"));
    }
    xml.push_str("</sitemapindex>\n");
    xml
}

/// Le sitemap d'une langue : ses pages réellement traduites.
pub fn localized(site: &SiteConfig, content: &Content, locale: Locale) -> String {
    let mut xml = format!(
        "{HEADER}<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\" xmlns:xhtml=\"http://www.w3.org/1999/xhtml\">\n"
    );
    for route in indexable_routes(content) {
        if !available_locales(content, &route).contains(&locale) {
            continue;
        }
        let url = escape(&site.absolute(&route.path(locale)));
        xml.push_str(&format!("<url><loc>{url}</loc>"));
        if let Some(date) = last_modified(content, &route) {
            xml.push_str(&format!("<lastmod>{date}</lastmod>"));
        }
        for (code, path) in alternates(content, &route) {
            let href = escape(&site.absolute(&path));
            xml.push_str(&format!(
                "<xhtml:link rel=\"alternate\" hreflang=\"{code}\" href=\"{href}\"/>"
            ));
        }
        xml.push_str("</url>\n");
    }
    xml.push_str("</urlset>\n");
    xml
}

/// La date de modification, seulement quand le contenu la donne.
fn last_modified<'a>(content: &'a Content, route: &Route) -> Option<&'a str> {
    let Route::Article(slug) = route else {
        return None;
    };
    let meta = &content.article(slug)?.meta;
    Some(meta.updated.as_ref().unwrap_or(&meta.published))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::content;

    #[test]
    fn the_index_lists_every_language() {
        let xml = index(&SiteConfig::default());
        for locale in Locale::ALL {
            let url = format!(
                "https://maxlestage.github.io/PERSONAL-WEBSITE/sitemap-{}.xml",
                locale.code()
            );
            assert!(xml.contains(&url), "{url}");
        }
    }

    #[test]
    fn only_translated_pages_are_listed() {
        let (site, content) = (SiteConfig::default(), content());
        let count = |locale| localized(&site, &content, locale).matches("<url>").count();
        assert_eq!(count(Locale::Fr), 11);
        assert_eq!(count(Locale::En), 10);
        assert_eq!(count(Locale::Es), 9);
        let xml = localized(&site, &content, Locale::Fr);
        assert_eq!(xml.matches("<lastmod>2026-01-02</lastmod>").count(), 1);
    }
}
