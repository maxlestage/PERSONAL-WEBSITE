//! Le CV : profil, postes, formations, atouts et langues.

use paquets::prelude::*;
use portfolio_content::cv::{Detail, Step, Text};

use super::paragraphs;
use super::technology::badges;
use crate::layout::Ctx;

/// Le profil du CV : titre, résumé, notes et informations pratiques.
pub fn cv_profile(ctx: &Ctx<'_>) -> Element {
    let cv = &ctx.content.cv;
    let mut texts = vec![cv.summary.get(ctx.locale).to_owned()];
    for note in &cv.notes {
        texts.push(note.get(ctx.locale).to_owned());
    }
    let title = cv.title.get(ctx.locale).to_owned();
    div()
        .class("cv-profile")
        .child(p().class("eyebrow").text(title))
        .child(paragraphs(&texts))
        .child(cv_details(ctx, &cv.facts))
}

/// Des intitulés et leur texte : informations, atouts ou langues parlées.
pub fn cv_details(ctx: &Ctx<'_>, details: &[Detail]) -> Element {
    let row = |detail: &Detail| {
        let name = detail.name.get(ctx.locale).to_owned();
        let text = detail.text.get(ctx.locale).to_owned();
        let term = el("dt").text(name);
        let value = el("dd").text(text);
        div().child(term).child(value)
    };
    let rows: Vec<Element> = details.iter().map(row).collect();
    el("dl").class("facts").children(rows)
}

/// Des postes ou des formations, du plus récent au plus ancien.
pub fn cv_steps(ctx: &Ctx<'_>, steps: &[Step]) -> Element {
    let items: Vec<Element> = steps.iter().map(|s| cv_step(ctx, s)).collect();
    ol().class("timeline").children(items)
}

/// Un poste ou une formation : période, intitulé, lieu, détail et technologies.
fn cv_step(ctx: &Ctx<'_>, step: &Step) -> Element {
    let text = |text: &Text| text.get(ctx.locale).to_owned();
    let mut place = step.organization.clone();
    if let Some(location) = &step.location {
        place.push_str(" · ");
        place.push_str(location.get(ctx.locale));
    }
    let details: Vec<Element> = step.details.iter().map(|d| li().text(text(d))).collect();
    let details = (!details.is_empty()).then(|| ul().class("bullets").children(details));
    let names = step.stack.iter().map(String::as_str);
    let stack = (!step.stack.is_empty()).then(|| badges(names));
    li().child(p().class("period").text(text(&step.period)))
        .child(el("h3").text(text(&step.role)))
        .child(p().class("muted").text(place))
        .children(details)
        .children(stack)
}
