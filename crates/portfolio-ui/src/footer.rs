//! Le pied de page, les liens publics et le retour en haut.

use paquets::prelude::*;
use portfolio_core::config::SITE_NAME;
use portfolio_seo::feed;

use crate::layout::{Ctx, external_link};
use crate::navigation::{MAIN, SECONDARY, section_links};

/// `SiteFooter` : toutes les sections et les liens publics.
pub fn site_footer(ctx: &Ctx<'_>) -> Element {
    footer().class("site-footer").child(
        div()
            .class("container footer-grid")
            .child(
                div()
                    .child(p().class("brand").text(SITE_NAME))
                    .child(p().class("muted").text(ctx.t().credits_text)),
            )
            .child(
                nav()
                    .class("footer-nav")
                    .attr("aria-label", ctx.t().footer_label)
                    .child(section_links(ctx, &MAIN))
                    .child(section_links(ctx, &SECONDARY)),
            )
            .child(
                div().child(social_links(ctx)).child(
                    p().child(
                        a().href(ctx.site.href(&feed::path(ctx.locale)))
                            .text(ctx.t().feed),
                    ),
                ),
            ),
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
