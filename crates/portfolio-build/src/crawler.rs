//! Le parcours des routes déclarées, à travers le client en mémoire de Paquets.

use std::sync::Arc;

use portfolio_content::Content;
use portfolio_core::{Error, Result, Route};
use portfolio_i18n::Locale;
use portfolio_seo::indexable_routes;

use crate::server::{Site, app};

/// Une page rendue.
#[derive(Clone, Debug)]
pub struct Rendered {
    /// Son chemin, sans le chemin de base.
    pub path: String,
    pub html: String,
}

/// Toutes les pages obligatoires, dans chaque langue.
pub fn required_routes(content: &Content) -> Vec<Route> {
    let mut routes = indexable_routes(content);
    routes.extend([Route::Offline, Route::NotFound]);
    routes
}

/// Rend chaque route dans chaque langue. Une seule page manquante arrête tout.
pub async fn crawl(site: Arc<Site>, routes: &[Route]) -> Result<Vec<Rendered>> {
    let mut app = app(site);
    // Aucun visiteur ici : la limite de débit bloquerait l'export.
    app.security(None);
    let client = app.test().await;
    let mut pages = Vec::new();
    for route in routes {
        let expected = if *route == Route::NotFound { 404 } else { 200 };
        for locale in Locale::ALL {
            let path = route.path(locale);
            let missing = |reason: String| Error::RequiredPage {
                path: path.clone(),
                reason,
            };
            let response = client.get(&path).await;
            let status = response.status().as_u16();
            if status != expected {
                return Err(missing(format!("statut {status} au lieu de {expected}")));
            }
            let policy = response
                .header("content-security-policy")
                .ok_or_else(|| missing("aucune CSP".to_owned()))?;
            let html = with_policy(&response.text(), policy)
                .ok_or_else(|| missing("aucun <head>".to_owned()))?;
            pages.push(Rendered { path, html });
        }
    }
    Ok(pages)
}

/// Recopie la politique de sécurité dans la page : GitHub Pages ne permet pas de
/// choisir ses en-têtes. `frame-ancestors` est ignoré dans une balise meta.
fn with_policy(html: &str, policy: &str) -> Option<String> {
    let policy: Vec<&str> = policy
        .split(';')
        .map(str::trim)
        .filter(|rule| !rule.is_empty() && !rule.starts_with("frame-ancestors"))
        .collect();
    let after = |start: &str| {
        let at = html.find(start)?;
        Some(at + html[at..].find('>')? + 1)
    };
    let at = after("<meta charset").or_else(|| after("<head"))?;
    let meta = format!(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"{}\"/>",
        portfolio_content::escape(&policy.join("; "))
    );
    Some(format!("{}{meta}{}", &html[..at], &html[at..]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_policy_follows_the_charset() {
        let html = "<html><head><meta charset=\"utf-8\"/><title>x</title></head></html>";
        let page = with_policy(html, "default-src 'self'; frame-ancestors 'none'").unwrap();
        assert!(page.contains(
            "<meta charset=\"utf-8\"/><meta http-equiv=\"Content-Security-Policy\" \
             content=\"default-src &#39;self&#39;\"/><title>"
        ));
        assert_eq!(with_policy("texte", "default-src 'self'"), None);
    }
}
