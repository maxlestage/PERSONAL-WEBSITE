//! La configuration du site : son origine et son chemin de base.

use url::Url;

use crate::errors::{Error, Result};

/// Le nom affiché du site.
pub const SITE_NAME: &str = "Maxime Nathan Lestage";

/// L'origine de publication sur GitHub Pages.
pub const DEFAULT_ORIGIN: &str = "https://maxlestage.github.io";

/// Le chemin de base de publication sur GitHub Pages.
pub const DEFAULT_BASE_PATH: &str = "/PERSONAL-WEBSITE/";

/// Où le site est publié. Tous les liens passent par cette configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SiteConfig {
    origin: String,
    /// Sans barre finale : vide à la racine, sinon `/PERSONAL-WEBSITE`.
    base: String,
}

impl Default for SiteConfig {
    fn default() -> Self {
        SiteConfig {
            origin: DEFAULT_ORIGIN.to_owned(),
            base: DEFAULT_BASE_PATH.trim_end_matches('/').to_owned(),
        }
    }
}

impl SiteConfig {
    /// Une configuration vérifiée : `origin` en HTTPS, `base_path` absolu.
    pub fn new(origin: &str, base_path: &str) -> Result<Self> {
        let origin = origin.trim_end_matches('/');
        check_external_url(origin)?;
        let base = base_path.trim_end_matches('/');
        let valid = base.is_empty()
            || (base.starts_with('/') && base[1..].split('/').all(is_valid_segment));
        if !valid {
            return Err(Error::BasePath(base_path.to_owned()));
        }
        Ok(SiteConfig {
            origin: origin.to_owned(),
            base: base.to_owned(),
        })
    }

    /// Le chemin de base, sans barre finale (vide à la racine).
    pub fn base(&self) -> &str {
        &self.base
    }

    /// Le lien d'un chemin du site : `/fr/` devient `/PERSONAL-WEBSITE/fr/`.
    pub fn href(&self, path: &str) -> String {
        format!("{}/{}", self.base, path.trim_start_matches('/'))
    }

    /// L'adresse absolue d'un chemin du site.
    pub fn absolute(&self, path: &str) -> String {
        format!("{}{}", self.origin, self.href(path))
    }
}

fn is_valid_segment(segment: &str) -> bool {
    !segment.is_empty()
        && segment != "."
        && segment != ".."
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// Accepte uniquement les adresses `https:` avec un hôte et les adresses `mailto:`.
pub fn check_external_url(value: &str) -> Result<()> {
    let refuse = |reason: &str| {
        Err(Error::Url {
            url: value.to_owned(),
            reason: reason.to_owned(),
        })
    };
    if value.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return refuse("espace ou caractère de contrôle");
    }
    let Ok(url) = Url::parse(value) else {
        return refuse("adresse illisible");
    };
    match url.scheme() {
        "https" if !url.username().is_empty() || url.password().is_some() => {
            refuse("identifiants dans l'adresse")
        }
        "https" => Ok(()),
        "mailto" if url.path().contains('@') => Ok(()),
        "mailto" => refuse("adresse e-mail incomplète"),
        _ => refuse("seuls https: et mailto: sont autorisés"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_stay_under_the_base_path() {
        let site = SiteConfig::default();
        assert_eq!(site.href("/fr/"), "/PERSONAL-WEBSITE/fr/");
        assert_eq!(site.href("site.css"), "/PERSONAL-WEBSITE/site.css");
        assert_eq!(
            site.absolute("/en/"),
            "https://maxlestage.github.io/PERSONAL-WEBSITE/en/"
        );
    }

    #[test]
    fn the_site_also_works_at_the_root() {
        let site = SiteConfig::new("https://example.com/", "/").unwrap();
        assert_eq!(site.base(), "");
        assert_eq!(site.href("/fr/"), "/fr/");
    }

    #[test]
    fn invalid_base_paths_are_refused() {
        for base in ["site", "/a/../b", "/a//b", "/a b", "/<x>"] {
            assert!(SiteConfig::new(DEFAULT_ORIGIN, base).is_err(), "{base}");
        }
    }

    #[test]
    fn dangerous_urls_are_refused() {
        for url in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "java\nscript:alert(1)",
            " javascript:alert(1)",
            "data:text/html,x",
            "http://example.com",
            "//example.com",
            "https://user:pass@example.com",
            "mailto:nobody",
        ] {
            assert!(check_external_url(url).is_err(), "{url}");
        }
        assert!(check_external_url("https://github.com/maxlestage").is_ok());
        assert!(check_external_url("mailto:someone@example.com").is_ok());
    }
}
