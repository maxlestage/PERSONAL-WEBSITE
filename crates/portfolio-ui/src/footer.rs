//! Le pied de page, les liens publics et le retour en haut.

use paquets::prelude::*;
use portfolio_core::Section;
use portfolio_core::config::SITE_NAME;
use portfolio_seo::feed;

use crate::layout::{Ctx, external_link};
use crate::navigation::{MAIN, SECONDARY, section_links};

/// `SiteFooter` : la devise, toutes les sections, les liens publics et le nom en grand.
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
    let identity = div()
        .child(p().class("brand").text(SITE_NAME))
        .child(p().class("muted").text(t.credits_text));
    let sections = nav()
        .class("footer-nav")
        .attr("aria-label", t.footer_label)
        .child(p().class("footer-title").text(t.menu))
        .child(
            div()
                .class("footer-lists")
                .child(section_links(ctx, &MAIN))
                .child(section_links(ctx, &SECONDARY)),
        );
    let links = div()
        .child(p().class("footer-title").text(contact))
        .child(social_links(ctx))
        .child(
            a().class("feed-link")
                .href(ctx.site.href(&feed::path(ctx.locale)))
                .text(t.feed),
        );
    let end = div()
        .class("footer-end")
        .child(p().class("muted").text(ctx.section_lead(Section::Home)))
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
