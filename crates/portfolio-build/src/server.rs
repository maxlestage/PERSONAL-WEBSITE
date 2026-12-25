//! L'application Paquets qui rend les pages, pour l'export et pour l'aperçu local.

use std::sync::Arc;

use paquets::prelude::{App, IntoResponse, Redirect, Request, Response};
use portfolio_content::Content;
use portfolio_core::{Route, SiteConfig};
use portfolio_i18n::Locale;
use portfolio_ui::github::Repositories;
use portfolio_ui::{Ctx, page};

/// Tout ce qu'il faut pour rendre le site.
pub struct Site {
    pub config: SiteConfig,
    pub content: Content,
    pub repositories: Repositories,
    pub version: String,
}

/// La page d'un chemin, ou la page introuvable dans la langue la plus proche.
fn respond(site: &Site, path: &str) -> Response {
    let render = |route: &Route, locale: Locale| {
        page(&Ctx {
            site: &site.config,
            content: &site.content,
            repositories: &site.repositories,
            version: &site.version,
            route,
            locale,
        })
    };
    let found = Route::parse(path).and_then(|(locale, route)| render(&route, locale));
    if let Some(page) = found {
        return page.into_response();
    }
    let code = path.trim_start_matches('/').split('/').next();
    let locale = code.and_then(Locale::parse).unwrap_or(Locale::Fr);
    match render(&Route::NotFound, locale) {
        Some(page) => page.into_response(),
        None => Response::new().status(404).send("404"),
    }
}

/// L'application. Ses chemins sont ceux du site, sans le chemin de base.
pub fn app(site: Arc<Site>) -> App {
    let mut app = App::new();
    app.get("/", |_req: Request| async { Redirect::to("/fr/") });
    for path in ["/:lang", "/:lang/:section", "/:lang/:section/:slug"] {
        let site = site.clone();
        app.get(path, move |req: Request| {
            let site = site.clone();
            async move { respond(&site, req.path()) }
        });
    }
    app.fallback(move |req: Request| {
        let site = site.clone();
        async move { respond(&site, req.path()) }
    });
    app
}
