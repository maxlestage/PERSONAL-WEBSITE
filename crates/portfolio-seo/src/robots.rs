//! `robots.txt`.

use portfolio_core::SiteConfig;

/// Tout le site est public ; les pages techniques portent `noindex`.
pub fn robots(site: &SiteConfig) -> String {
    format!(
        "User-agent: *\nAllow: /\n\nSitemap: {}\n",
        site.absolute("/sitemap.xml")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sitemap_is_under_the_base_path() {
        assert!(
            robots(&SiteConfig::default())
                .contains("Sitemap: https://maxlestage.github.io/PERSONAL-WEBSITE/sitemap.xml\n")
        );
    }
}
