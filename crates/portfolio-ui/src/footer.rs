//! Le pied de page, les liens publics et le retour en haut.

use paquets::prelude::*;
use portfolio_core::config::SITE_NAME;
use portfolio_core::{Route, Section};
use portfolio_seo::feed;

use crate::header::language_switcher;
use crate::layout::{Ctx, external_link};
use crate::navigation::{MAIN, SECONDARY, section_links};

/// Le dépôt de ce site.
const SOURCE: &str = "https://github.com/maxlestage/PERSONAL-WEBSITE";

/// `SiteFooter` : la devise, l'identité et la langue, le plan du site, tous les projets,
/// les liens publics et le nom en grand.
pub fn site_footer(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let contact = ctx.section_name(Section::Contact);
    let invitation = div()
        .class("footer-cta")
        .child(
            p().class("footer-slogan")
                .attr("lang", "en")
                .text("Building the future, one system at a time."),
        )
        .child(
            div()
                .class("actions")
                .child(
                    a().class("button primary")
                        .href(ctx.section_link(Section::Projects))
                        .text(t.hero_projects),
                )
                .child(
                    a().class("button")
                        .href(ctx.section_link(Section::Contact))
                        .text(contact),
                ),
        );
    let place = ctx.content.cv.facts.first().map(|place| {
        let text = place.text.get(ctx.locale).to_owned();
        p().class("muted").text(text)
    });
    let identity = div()
        .child(p().class("brand").text(SITE_NAME))
        .child(p().text(ctx.content.cv.title.get(ctx.locale).to_owned()))
        .children(place)
        .child(p().class("footer-title").text(t.language))
        .child(language_switcher(ctx, "languages big"));
    let sections = column(t.site_plan)
        .child(section_links(ctx, &MAIN))
        .child(section_links(ctx, &SECONDARY));
    let projects = ctx.content.projects.iter().map(|project| {
        let route = Route::Project(project.slug.clone());
        let mut link = a().href(ctx.link(&route)).text(project.name.clone());
        if *ctx.route == route {
            link = link.attr("aria-current", "page");
        }
        li().child(link)
    });
    let projects = column(ctx.section_name(Section::Projects))
        .child(ul().class("footer-projects").children(projects));
    let links = div()
        .child(p().class("footer-title").text(contact))
        .child(social_links(ctx))
        .child(
            a().class("feed-link")
                .href(ctx.site.href(&feed::path(ctx.locale)))
                .text(t.feed),
        )
        .child(p().child(external_link(ctx, SOURCE, t.source_code).class("feed-link")));
    let end = div()
        .class("footer-end")
        .child(
            div()
                .child(p().class("muted").text(format!("© {SITE_NAME}")))
                .child(p().class("muted").text(t.credits_text)),
        )
        .child(back_to_top(ctx));
    footer().class("site-footer").child(
        div()
            .class("container")
            .child(invitation)
            .child(
                div()
                    .class("footer-grid")
                    .child(identity)
                    .child(sections)
                    .child(projects)
                    .child(links),
            )
            .child(
                p().class("brand footer-giant")
                    .attr("aria-hidden", "true")
                    .text(SITE_NAME),
            )
            .child(end),
    )
}

/// Une colonne de liens, annoncée par son titre.
fn column(title: &'static str) -> Element {
    nav()
        .class("footer-nav")
        .attr("aria-label", title)
        .child(p().class("footer-title").text(title))
}

/// `SocialLinks` : les liens professionnels du profil.
pub fn social_links(ctx: &Ctx<'_>) -> Element {
    ul().class("social-links").children(
        ctx.content
            .profile
            .links
            .iter()
            .map(|link| li().child(external_link(ctx, &link.url, &link.label))),
    )
}

/// `BackToTop` : une ancre, utilisable sans script.
pub fn back_to_top(ctx: &Ctx<'_>) -> Element {
    a().class("back-to-top")
        .href("#top")
        .attr("aria-label", ctx.t().back_to_top)
        .child(span().attr("aria-hidden", "true").text("↑"))
}
