//! `HeroSection` : la présentation de l'accueil.

use paquets::prelude::*;
use portfolio_core::{Route, Section};

use crate::cards::category_name;
use crate::layout::Ctx;

/// La devise, l'accroche, les deux accès principaux et la bande des projets mis en avant.
pub fn hero_section(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let line = |text: &'static str| {
        span()
            .class("line")
            .child(span().class("line-in").text(text))
    };
    let name = ctx.content.profile.name.clone();
    let intro = div()
        .class("hero-cols")
        .child(p().class("hero-name").text(name))
        .child(p().class("lead").text(t.hero_lead));
    let actions = div()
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
        );
    let projects: Vec<Element> = ctx
        .content
        .projects
        .iter()
        .filter(|project| project.featured)
        .map(|project| {
            let category = category_name(t, project.category);
            let link = a()
                .href(ctx.link(&Route::Project(project.slug.clone())))
                .text(project.name.clone());
            li().child(p().class("strip-head").text(category))
                .child(link)
        })
        .collect();
    let strip = ul()
        .class("strip")
        .attr("aria-label", ctx.section_name(Section::Projects))
        .children(projects);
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
                    .child(line("Building the future, "))
                    .child(line("one system at a time.")),
            )
            .child(intro)
            .child(actions)
            .child(strip),
    )
}

/// Les technologies en grand. Ce bandeau est décoratif : l'accueil en donne aussi la
/// liste.
pub fn marquee(names: &[&str]) -> Element {
    let track = |class: &'static str| {
        let repeated = names.iter().cycle().take(names.len() * 4);
        div()
            .class(class)
            .children(repeated.map(|name| span().text((*name).to_owned())))
    };
    div()
        .class("marquee")
        .attr("aria-hidden", "true")
        .child(track("marquee-track"))
        .child(track("marquee-track reverse"))
}
