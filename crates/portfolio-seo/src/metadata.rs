//! Le titre, la description et les balises sociales de chaque page.

use paquets::active::Seo;
use portfolio_content::Content;
use portfolio_core::config::SITE_NAME;
use portfolio_core::{Route, Section, SiteConfig};
use portfolio_i18n::Locale;

use crate::canonical::{alternates, canonical_path};
use crate::structured_data;

/// L'image de partage, produite par le générateur.
pub const SHARE_IMAGE: &str = "/assets/images/og-image.png";

/// Le titre et la description d'une page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageMeta {
    /// Le nom de la page, sans celui du site.
    pub name: String,
    /// Le contenu de `<title>`.
    pub title: String,
    pub description: String,
}

/// Le titre et la description d'une page, ou `None` si son contenu n'existe pas.
pub fn page_meta(content: &Content, route: &Route, locale: Locale) -> Option<PageMeta> {
    let t = locale.texts();
    let (name, description) = match route {
        Route::Section(section) => {
            let index = Section::ALL.iter().position(|s| s == section)?;
            (
                t.sections[index].to_owned(),
                t.section_leads[index].to_owned(),
            )
        }
        Route::Project(slug) => {
            let project = content.project(slug)?;
            let (_, text) = project.translations.best(locale)?;
            (project.name.clone(), text.description.clone())
        }
        Route::Article(slug) => {
            let article = content.article(slug)?;
            let (_, text) = article.meta.translations.best(locale)?;
            (text.title.clone(), text.description.clone())
        }
        Route::Offline => (t.offline_title.to_owned(), t.offline_text.to_owned()),
        Route::NotFound => (t.not_found_title.to_owned(), t.not_found_text.to_owned()),
    };
    let title = match route {
        Route::Section(Section::Home) => SITE_NAME.to_owned(),
        _ => format!("{name} · {SITE_NAME}"),
    };
    Some(PageMeta {
        name,
        title,
        description,
    })
}

/// Les balises de référencement d'une page, hors titre et description.
pub fn seo(site: &SiteConfig, content: &Content, route: &Route, locale: Locale) -> Seo {
    let mut seo = Seo::new()
        .site_name(SITE_NAME)
        .base_url(site.absolute("/").trim_end_matches('/').to_owned())
        .image(SHARE_IMAGE)
        .meta_property("og:image:width", "1200")
        .meta_property("og:image:height", "630")
        .meta_property("og:image:alt", SITE_NAME)
        .og_type(match route {
            Route::Article(_) => "article",
            Route::Section(Section::About) => "profile",
            _ => "website",
        })
        .locale(locale.open_graph())
        .meta_name("author", content.profile.name.clone());
    if !route.is_indexable() {
        return seo.noindex(true);
    }
    seo = seo.canonical(canonical_path(content, route, locale));
    for (code, path) in alternates(content, route) {
        seo = seo.alternate(code, path);
    }
    seo.json_ld(structured_data::graph(site, content, route, locale))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::content;

    #[test]
    fn every_page_has_a_title_and_a_description() {
        let content = content();
        let mut routes = crate::indexable_routes(&content);
        routes.extend([Route::Offline, Route::NotFound]);
        for locale in Locale::ALL {
            for route in &routes {
                let meta = page_meta(&content, route, locale).unwrap();
                assert!(meta.title.contains(SITE_NAME), "{route:?}");
                assert!(!meta.description.is_empty(), "{route:?}");
            }
        }
    }

    #[test]
    fn unknown_contents_have_no_page() {
        let route = Route::Project("absent".into());
        assert_eq!(page_meta(&content(), &route, Locale::Fr), None);
    }
}
