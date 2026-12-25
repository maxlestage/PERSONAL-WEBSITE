//! `HeroSection` : la présentation de l'accueil.

use paquets::prelude::*;
use portfolio_core::Section;

use crate::layout::Ctx;

/// La devise, l'accroche et les deux accès principaux.
pub fn hero_section(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    section().class("hero").child(
        div()
            .class("container")
            .child(
                p().class("eyebrow")
                    .attr("lang", "en")
                    .text("ENGINEERING · INNOVATION · RUST"),
            )
            .child(
                h1().attr("lang", "en")
                    .text("Building the future, one system at a time."),
            )
            .child(p().class("lead").text(t.hero_lead))
            .child(
                div()
                    .class("actions")
                    .child(
                        a().class("button primary")
                            .href(ctx.section_link(Section::Projects))
                            .text(t.hero_projects)
                            .child(span().attr("aria-hidden", "true").text(" ↗")),
                    )
                    .child(
                        a().class("button")
                            .href(ctx.section_link(Section::Career))
                            .text(t.hero_career),
                    ),
            ),
    )
}
