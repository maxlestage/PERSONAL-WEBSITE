//! Les pages de message : adresse inconnue et absence de connexion.

use paquets::prelude::*;
use portfolio_core::Section;

use crate::layout::Ctx;

/// `NotFoundPage` : l'adresse ne correspond à aucune page.
pub fn not_found_page(ctx: &Ctx<'_>) -> Element {
    message(ctx, "404", ctx.t().not_found_title, ctx.t().not_found_text)
}

/// La page affichée hors connexion.
pub fn offline_page(ctx: &Ctx<'_>) -> Element {
    message(ctx, "offline", ctx.t().offline_title, ctx.t().offline_text)
}

fn message(
    ctx: &Ctx<'_>,
    code: &'static str,
    title: &'static str,
    text: &'static str,
) -> Element {
    div()
        .class("container message")
        .child(p().class("eyebrow").attr("aria-hidden", "true").text(code))
        .child(h1().text(title))
        .child(p().class("lead").text(text))
        .child(
            a().class("button primary")
                .href(ctx.section_link(Section::Home))
                .text(ctx.t().back_home),
        )
}
