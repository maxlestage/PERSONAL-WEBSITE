//! Les trois langues du site.

/// Une langue du site, préfixe de toutes ses adresses (`/fr/`, `/en/`, `/es/`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Locale {
    Fr,
    En,
    Es,
}

impl Locale {
    /// Toutes les langues, la langue par défaut en premier.
    pub const ALL: [Locale; 3] = [Locale::Fr, Locale::En, Locale::Es];

    /// La langue proposée quand aucune autre ne convient (`x-default`).
    pub const DEFAULT: Locale = Locale::Fr;

    /// Le code de l'attribut HTML `lang` et des adresses.
    pub fn code(self) -> &'static str {
        match self {
            Locale::Fr => "fr",
            Locale::En => "en",
            Locale::Es => "es",
        }
    }

    /// Le code attendu par Open Graph (`og:locale`).
    pub fn open_graph(self) -> &'static str {
        match self {
            Locale::Fr => "fr_FR",
            Locale::En => "en_US",
            Locale::Es => "es_ES",
        }
    }

    /// Le nom de la langue, écrit dans cette langue.
    pub fn name(self) -> &'static str {
        match self {
            Locale::Fr => "Français",
            Locale::En => "English",
            Locale::Es => "Español",
        }
    }

    /// La langue d'un code exact (`fr`), sinon `None`.
    pub fn parse(code: &str) -> Option<Locale> {
        Locale::ALL.into_iter().find(|l| l.code() == code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_round_trip() {
        for locale in Locale::ALL {
            assert_eq!(Locale::parse(locale.code()), Some(locale));
        }
        assert_eq!(Locale::parse("de"), None);
        assert_eq!(Locale::parse("FR"), None);
    }
}
