//! Les adresses canoniques et les versions linguistiques de chaque page.

use portfolio_content::Content;
use portfolio_core::{Route, Section};
use portfolio_i18n::Locale;

/// Toutes les pages indexables : les sections, les projets et les articles.
pub fn indexable_routes(content: &Content) -> Vec<Route> {
    let sections = Section::ALL.into_iter().map(Route::Section);
    let projects = content
        .projects
        .iter()
        .map(|p| Route::Project(p.slug.clone()));
    let articles = content
        .articles
        .iter()
        .map(|a| Route::Article(a.slug.clone()));
    sections.chain(projects).chain(articles).collect()
}

/// Les langues dans lesquelles la page est réellement traduite.
pub fn available_locales(content: &Content, route: &Route) -> Vec<Locale> {
    Locale::ALL
        .into_iter()
        .filter(|&locale| match route {
            Route::Project(slug) => content
                .project(slug)
                .is_some_and(|p| p.translations.exact(locale).is_some()),
            Route::Article(slug) => content
                .article(slug)
                .is_some_and(|a| a.bodies.exact(locale).is_some()),
            _ => true,
        })
        .collect()
}

/// Le chemin canonique : la page elle-même, ou la version dont elle reprend le
/// texte quand sa langue n'est pas disponible.
pub fn canonical_path(content: &Content, route: &Route, locale: Locale) -> String {
    let available = available_locales(content, route);
    let shown = if available.contains(&locale) {
        locale
    } else {
        available.first().copied().unwrap_or(locale)
    };
    route.path(shown)
}

/// Les couples `hreflang` et chemin, `x-default` compris.
pub fn alternates(content: &Content, route: &Route) -> Vec<(&'static str, String)> {
    let available = available_locales(content, route);
    let mut links: Vec<_> = available
        .iter()
        .map(|l| (l.code(), route.path(*l)))
        .collect();
    if let Some(first) = available.first() {
        // `Locale::ALL` commence par la langue par défaut.
        links.push(("x-default", route.path(*first)));
    }
    links
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::content;

    #[test]
    fn untranslated_pages_point_to_the_shown_version() {
        let content = content();
        let route = Route::Project("demo".into());
        assert_eq!(
            canonical_path(&content, &route, Locale::Es),
            "/fr/projets/demo/"
        );
        let codes: Vec<_> = alternates(&content, &route)
            .into_iter()
            .map(|(code, _)| code)
            .collect();
        assert_eq!(codes, ["fr", "x-default"]);
    }

    #[test]
    fn sections_exist_in_every_language() {
        let content = content();
        let route = Route::Section(Section::About);
        assert_eq!(alternates(&content, &route).len(), 4);
        assert_eq!(
            canonical_path(&content, &route, Locale::Es),
            "/es/sobre-mi/"
        );
        assert_eq!(indexable_routes(&content).len(), 11);
    }
}
