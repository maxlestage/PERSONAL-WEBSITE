//! Le CV : profil, informations pratiques, atouts et langues.

use paquets::prelude::*;
use portfolio_content::cv::Detail;

use super::paragraphs;
use crate::layout::Ctx;

/// Le profil du CV : titre, résumé, notes et informations pratiques.
pub fn cv_profile(ctx: &Ctx<'_>) -> Element {
    let cv = &ctx.content.cv;
    let mut texts = vec![
        cv.summary.get(ctx.locale).to_owned(),
        cv.rust.get(ctx.locale).to_owned(),
    ];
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
