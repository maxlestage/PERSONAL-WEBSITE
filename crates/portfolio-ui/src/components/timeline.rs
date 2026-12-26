//! `Timeline` : la chronologie du parcours.

use paquets::prelude::*;

use super::date;
use crate::layout::{Ctx, external_link};

/// Les étapes du parcours, chacune avec sa source.
pub fn timeline(ctx: &Ctx<'_>) -> Element {
    ol().class("timeline")
        .children(ctx.content.timeline.iter().filter_map(|entry| {
            let (shown, text) = entry.translations.best(ctx.locale)?;
            Some(
                li().children(entry.date.as_deref().map(date))
                    .child(
                        div()
                            .attr("lang", shown.code())
                            .child(el("h3").text(text.title.clone()))
                            .child(p().text(text.text.clone())),
                    )
                    .child(p().child(external_link(ctx, &entry.source, ctx.t().source))),
            )
        }))
}
