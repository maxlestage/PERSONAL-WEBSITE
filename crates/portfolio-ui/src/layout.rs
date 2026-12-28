//! La structure commune à toutes les pages.

use paquets::prelude::*;
use portfolio_content::{Content, escape};
use portfolio_core::{Route, Section, SiteConfig};
use portfolio_i18n::{Locale, Texts};
use portfolio_seo::{feed, page_meta, seo};

use crate::footer::site_footer;
use crate::github::Repositories;
use crate::header::site_header;
use crate::navigation::{breadcrumb, mobile_navigation, next_pages};
use crate::sections;

/// Ce dont une page a besoin pour être rendue.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub site: &'a SiteConfig,
    pub content: &'a Content,
    pub repositories: &'a Repositories,
    /// L'empreinte des ressources, pour que chaque version ait ses adresses.
    pub version: &'a str,
    pub route: &'a Route,
    pub locale: Locale,
}

impl Ctx<'_> {
    pub fn t(&self) -> &'static Texts {
        self.locale.texts()
    }

    /// Le lien d'une page dans la langue courante.
    pub fn link(&self, route: &Route) -> String {
        self.site.href(&route.path(self.locale))
    }

    pub fn section_link(&self, section: Section) -> String {
        self.link(&Route::Section(section))
    }

    pub fn section_name(&self, section: Section) -> &'static str {
        self.t().sections[position(section)]
    }

    pub fn section_lead(&self, section: Section) -> &'static str {
        self.t().section_leads[position(section)]
    }
}

fn position(section: Section) -> usize {
    Section::ALL
        .iter()
        .position(|s| *s == section)
        .unwrap_or_default()
}

/// Un lien externe, annoncé comme ouvrant un nouvel onglet.
pub fn external_link(ctx: &Ctx<'_>, url: &str, label: &str) -> Element {
    a().href(url.to_owned())
        .attr("target", "_blank")
        .attr("rel", "noopener noreferrer")
        .text(label.to_owned())
        .child(span().attr("aria-hidden", "true").text(" ↗"))
        .child(
            span()
                .class("sr-only")
                .text(format!(" ({})", ctx.t().new_tab)),
        )
}

/// L'avertissement affiché quand un contenu n'existe pas dans la langue de la page.
pub fn unavailable_notice(ctx: &Ctx<'_>, shown: Locale) -> Option<Element> {
    (shown != ctx.locale).then(|| {
        p().class("notice")
            .text(ctx.t().unavailable.replace("{}", shown.name()))
    })
}

/// La page d'une route, ou `None` si son contenu n'existe pas.
pub fn page(ctx: &Ctx<'_>) -> Option<Page> {
    let meta = page_meta(ctx.content, ctx.route, ctx.locale)?;
    let content = sections::content(ctx)?;
    let href = |path: &str| escape(&ctx.site.href(path));
    let version = escape(ctx.version);
    let head = format!(
        "<meta name=\"color-scheme\" content=\"light\"/>\
         <meta name=\"theme-color\" content=\"#f5f3ee\"/>\
         <link rel=\"icon\" href=\"{}\" type=\"image/svg+xml\"/>\
         <link rel=\"apple-touch-icon\" href=\"{}\"/>\
         <link rel=\"manifest\" href=\"{}\"/>\
         <link rel=\"alternate\" type=\"application/rss+xml\" title=\"{}\" href=\"{}\"/>\
         <script src=\"{}?v={version}\" data-base=\"{}\"></script>\
         <script src=\"{}?v={version}\" defer=\"\"></script>",
        href("/favicon.svg"),
        href("/assets/icons/apple-touch-icon.png"),
        href("/site.webmanifest"),
        escape(ctx.t().feed),
        href(&feed::path(ctx.locale)),
        href("/site.js"),
        href("/"),
        href("/motion.js"),
    );
    let body = div()
        .class("site")
        .id("top")
        .child(a().class("skip").href("#main").text(ctx.t().skip))
        .child(site_header(ctx))
        .child(mobile_navigation(ctx))
        .child(
            main()
                .id("main")
                .attr("tabindex", "-1")
                .children(breadcrumb(ctx))
                .child(content)
                .children(next_pages(ctx)),
        )
        .child(site_footer(ctx));
    let status = if *ctx.route == Route::NotFound {
        404
    } else {
        200
    };
    Some(
        Page::new(meta.title)
            .lang(ctx.locale.code())
            .description(meta.description)
            .seo(seo(ctx.site, ctx.content, ctx.route, ctx.locale))
            .plain()
            .stylesheet(ctx.site.href(&format!("/site.css?v={}", ctx.version)))
            .head(head)
            .status(status)
            .body(body),
    )
}
