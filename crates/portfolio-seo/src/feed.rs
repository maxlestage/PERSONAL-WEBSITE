//! Le flux RSS du journal, un par langue.

use portfolio_content::{Content, escape};
use portfolio_core::config::SITE_NAME;
use portfolio_core::{Route, Section, SiteConfig};
use portfolio_i18n::Locale;

use crate::metadata::page_meta;

/// Le chemin du flux d'une langue.
pub fn path(locale: Locale) -> String {
    format!("/{}/feed.xml", locale.code())
}

/// Le flux RSS 2.0 des articles traduits dans la langue.
pub fn rss(site: &SiteConfig, content: &Content, locale: Locale) -> String {
    let journal = Route::Section(Section::Journal);
    let (name, description) = page_meta(content, &journal, locale)
        .map(|m| (m.name, m.description))
        .unwrap_or_default();
    let mut xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\" xmlns:atom=\"http://www.w3.org/2005/Atom\">\n<channel>\n<title>{}</title>\n<link>{}</link>\n<description>{}</description>\n<language>{}</language>\n<atom:link href=\"{}\" rel=\"self\" type=\"application/rss+xml\"/>\n",
        escape(&format!("{SITE_NAME} · {name}")),
        escape(&site.absolute(&journal.path(locale))),
        escape(&description),
        locale.code(),
        escape(&site.absolute(&path(locale))),
    );
    for article in &content.articles {
        let Some(text) = article.meta.translations.exact(locale) else {
            continue;
        };
        let route = Route::Article(article.slug.clone());
        let url = escape(&site.absolute(&route.path(locale)));
        xml.push_str(&format!(
            "<item>\n<title>{}</title>\n<link>{url}</link>\n<guid isPermaLink=\"true\">{url}</guid>\n<description>{}</description>\n<category>{}</category>\n<pubDate>{}</pubDate>\n</item>\n",
            escape(&text.title),
            escape(&text.description),
            escape(&text.category),
            rfc822(&article.meta.published),
        ));
    }
    xml.push_str("</channel>\n</rss>\n");
    xml
}

/// Une date `AAAA-MM-JJ` déjà validée, au format RFC 822 attendu par RSS.
fn rfc822(date: &str) -> String {
    const DAYS: [&str; 7] = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    // Méthode de Sakamoto pour le jour de la semaine.
    const SHIFTS: [usize; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let mut parts = date.split('-').map(|p| p.parse::<usize>().unwrap_or(1));
    let mut next = || parts.next().unwrap_or(1).max(1);
    let (year, month, day) = (next(), next().min(12), next());
    let y = if month < 3 { year - 1 } else { year };
    let weekday = (y + y / 4 - y / 100 + y / 400 + SHIFTS[month - 1] + day) % 7;
    format!(
        "{}, {day:02} {} {year:04} 00:00:00 GMT",
        DAYS[weekday],
        MONTHS[month - 1]
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::content;

    #[test]
    fn dates_have_the_right_weekday() {
        assert_eq!(rfc822("2024-02-29"), "Thu, 29 Feb 2024 00:00:00 GMT");
        assert_eq!(rfc822("2026-01-02"), "Fri, 02 Jan 2026 00:00:00 GMT");
    }

    #[test]
    fn the_feed_lists_translated_articles_and_escapes_them() {
        let (site, content) = (SiteConfig::default(), content());
        let fr = rss(&site, &content, Locale::Fr);
        assert_eq!(fr.matches("<item>").count(), 1);
        assert!(fr.contains("<title>R&amp;D</title>"));
        assert!(fr.contains("/PERSONAL-WEBSITE/fr/journal/note/"));
        assert_eq!(
            rss(&site, &content, Locale::Es).matches("<item>").count(),
            0
        );
    }
}
