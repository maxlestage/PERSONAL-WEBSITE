//! Les routes du site, dans chaque langue.

use portfolio_i18n::Locale;

/// Les neuf sections du site.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Home,
    About,
    Projects,
    Technologies,
    Ecosystem,
    Journal,
    Career,
    Contact,
    Legal,
}

impl Section {
    /// Toutes les sections, dans l'ordre du site.
    pub const ALL: [Section; 9] = [
        Section::Home,
        Section::About,
        Section::Projects,
        Section::Technologies,
        Section::Ecosystem,
        Section::Journal,
        Section::Career,
        Section::Contact,
        Section::Legal,
    ];

    /// Le segment d'adresse de la section (vide pour l'accueil).
    pub fn slug(self, locale: Locale) -> &'static str {
        let [fr, en, es] = match self {
            Section::Home => ["", "", ""],
            Section::About => ["a-propos", "about", "sobre-mi"],
            Section::Projects => ["projets", "projects", "proyectos"],
            Section::Technologies => ["technologies", "technologies", "tecnologias"],
            Section::Ecosystem => ["ecosysteme", "ecosystem", "ecosistema"],
            Section::Journal => ["journal", "journal", "diario"],
            Section::Career => ["parcours", "career", "trayectoria"],
            Section::Contact => ["contact", "contact", "contacto"],
            Section::Legal => ["informations-legales", "legal", "aviso-legal"],
        };
        match locale {
            Locale::Fr => fr,
            Locale::En => en,
            Locale::Es => es,
        }
    }
}

/// Une page du site, indépendamment de sa langue.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Section(Section),
    Project(String),
    Article(String),
    Offline,
    NotFound,
}

const NOT_FOUND: &str = "404";

fn offline_slug(locale: Locale) -> &'static str {
    match locale {
        Locale::Fr => "hors-ligne",
        Locale::En => "offline",
        Locale::Es => "sin-conexion",
    }
}

impl Route {
    /// Le chemin de la page, sans le chemin de base : `/fr/projets/ryvex/`.
    pub fn path(&self, locale: Locale) -> String {
        let lang = locale.code();
        match self {
            Route::Section(Section::Home) => format!("/{lang}/"),
            Route::Section(section) => format!("/{lang}/{}/", section.slug(locale)),
            Route::Project(slug) => {
                format!("/{lang}/{}/{slug}/", Section::Projects.slug(locale))
            }
            Route::Article(slug) => {
                format!("/{lang}/{}/{slug}/", Section::Journal.slug(locale))
            }
            Route::Offline => format!("/{lang}/{}/", offline_slug(locale)),
            Route::NotFound => format!("/{lang}/{NOT_FOUND}/"),
        }
    }

    /// La page d'un chemin, avec ou sans barre finale. Un projet ou un article
    /// reconnu ici peut ne pas exister : le contenu le vérifie.
    pub fn parse(path: &str) -> Option<(Locale, Route)> {
        let path = path.strip_prefix('/')?;
        let path = path.strip_suffix('/').unwrap_or(path);
        let mut segments = path.split('/');
        let locale = Locale::parse(segments.next()?)?;
        let first = segments.next();
        let second = segments.next();
        if segments.next().is_some() {
            return None;
        }
        let Some(first) = first else {
            return Some((locale, Route::Section(Section::Home)));
        };
        let section = Section::ALL
            .into_iter()
            .find(|s| *s != Section::Home && s.slug(locale) == first);
        let route = match (section, second) {
            (Some(section), None) => Route::Section(section),
            (Some(Section::Projects), Some(slug)) if is_valid_slug(slug) => {
                Route::Project(slug.to_owned())
            }
            (Some(Section::Journal), Some(slug)) if is_valid_slug(slug) => {
                Route::Article(slug.to_owned())
            }
            (None, None) if first == offline_slug(locale) => Route::Offline,
            (None, None) if first == NOT_FOUND => Route::NotFound,
            _ => return None,
        };
        Some((locale, route))
    }

    /// Si la page figure dans les sitemaps et peut être indexée.
    pub fn is_indexable(&self) -> bool {
        !matches!(self, Route::Offline | Route::NotFound)
    }
}

/// Un identifiant de contenu : minuscules ASCII, chiffres et tirets simples.
pub fn is_valid_slug(slug: &str) -> bool {
    slug.split('-').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_paths_are_localized() {
        let route = Route::Project("ryvex".into());
        assert_eq!(route.path(Locale::Fr), "/fr/projets/ryvex/");
        assert_eq!(route.path(Locale::En), "/en/projects/ryvex/");
        assert_eq!(route.path(Locale::Es), "/es/proyectos/ryvex/");
    }

    #[test]
    fn every_route_round_trips() {
        let mut routes: Vec<Route> = Section::ALL.into_iter().map(Route::Section).collect();
        routes.extend([
            Route::Project("ryvex".into()),
            Route::Article("un-article".into()),
            Route::Offline,
            Route::NotFound,
        ]);
        for locale in Locale::ALL {
            for route in &routes {
                let path = route.path(locale);
                assert_eq!(Route::parse(&path), Some((locale, route.clone())), "{path}");
            }
        }
    }

    #[test]
    fn unknown_paths_are_refused() {
        for path in [
            "",
            "/",
            "/de/",
            "/fr/projects/",
            "/fr/projets/../",
            "/fr/projets/ryvex/x/",
            "/fr/contact/x/",
            "/fr//",
        ] {
            assert_eq!(Route::parse(path), None, "{path}");
        }
    }

    #[test]
    fn slugs_are_strict() {
        assert!(is_valid_slug("ryvex-2"));
        for slug in ["", "-a", "a--b", "A", "a/b", "..", "é"] {
            assert!(!is_valid_slug(slug), "{slug}");
        }
    }
}
