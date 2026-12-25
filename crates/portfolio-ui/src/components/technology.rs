//! Les technologies : étiquettes et catalogue.

use paquets::prelude::*;

use crate::layout::Ctx;

/// `TechnologyBadge` : une technologie.
pub fn technology_badge(name: &str) -> Element {
    li().class("badge").text(name.to_owned())
}

/// Une liste d'étiquettes.
pub fn badges<'a>(names: impl IntoIterator<Item = &'a str>) -> Element {
    let badges: Vec<Element> = names.into_iter().map(technology_badge).collect();
    ul().class("badges").children(badges)
}

/// `TechnologyGrid` : les technologies par famille.
pub fn technology_grid(ctx: &Ctx<'_>) -> Element {
    div()
        .class("grid")
        .children(ctx.content.technologies.iter().filter_map(|group| {
            let (shown, title) = group.title.best(ctx.locale)?;
            Some(
                section()
                    .class("card")
                    .child(h2().attr("lang", shown.code()).text(title.clone()))
                    .child(badges(group.items.iter().map(String::as_str))),
            )
        }))
}
