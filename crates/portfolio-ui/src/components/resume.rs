//! Les parties rédigées du CV : postes, formations, compétences, projets et articles.

use paquets::prelude::*;
use portfolio_content::{Project, Step};
use portfolio_core::Route;

use crate::cards::category_name;
use crate::layout::Ctx;

/// Le nombre d'articles repris sur l'accueil.
const RECENT: usize = 3;

/// Une entrée : ce qui la situe à gauche, son texte à droite.
fn entry(aside: Vec<Element>, title: Element, text: Vec<Element>) -> Element {
    let body = div().class("entry-text").child(title).children(text);
    li().class("entry")
        .child(div().class("entry-aside").children(aside))
        .child(body)
}

fn aside(class: &'static str, text: &str) -> Element {
    p().class(class).text(text.to_owned())
}

/// Des postes ou des formations racontés, du plus récent au plus ancien.
pub fn entries(ctx: &Ctx<'_>, steps: &[Step]) -> Element {
    let item = |step: &Step| {
        let mut place = vec![
            aside("period", step.period.get(ctx.locale)),
            aside("entry-name", &step.organization),
        ];
        if let Some(location) = &step.location {
            place.push(aside("muted", location.get(ctx.locale)));
        }
        let title = el("h3").text(step.role.get(ctx.locale).to_owned());
        let mut text = Vec::new();
        if let Some(story) = &step.story {
            text.push(p().text(story.get(ctx.locale).to_owned()));
        }
        if !step.stack.is_empty() {
            text.push(p().class("entry-stack").text(step.stack.join(" · ")));
        }
        entry(place, title, text)
    };
    ol().class("entries").children(steps.iter().map(item))
}

/// Des postes sur une ligne chacun : la période, le métier et l'entreprise.
pub fn records(ctx: &Ctx<'_>, steps: &[Step]) -> Element {
    let item = |step: &Step| {
        li().child(aside("period", step.period.get(ctx.locale)))
            .child(aside("record-role", step.role.get(ctx.locale)))
            .child(aside("muted", &step.organization))
    };
    ol().class("records").children(steps.iter().map(item))
}

/// Les compétences, écrites groupe par groupe.
pub fn skills(ctx: &Ctx<'_>) -> Element {
    let groups = ctx.content.technologies.iter().filter_map(|group| {
        let (shown, title) = group.title.best(ctx.locale)?;
        let title = el("dt").attr("lang", shown.code()).text(title.clone());
        let items = el("dd").text(group.items.join(", "));
        Some(div().child(title).child(items))
    });
    el("dl").class("facts").children(groups)
}

/// Les projets mis en avant avec leur histoire, puis tous les autres en une phrase.
pub fn projects(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let link = |project: &Project| {
        let link = a().href(ctx.link(&Route::Project(project.slug.clone())));
        el("h3").child(link.text(project.name.clone()))
    };
    let (main, others): (Vec<&Project>, Vec<&Project>) =
        ctx.content.projects.iter().partition(|p| p.featured);
    let main = main.into_iter().map(|project| {
        let mut texts = Vec::new();
        if let Some((shown, text)) = project.translations.best(ctx.locale) {
            let lang = shown.code();
            texts.push(
                p().class("entry-lead")
                    .attr("lang", lang)
                    .text(text.description.clone()),
            );
            texts.extend(
                text.story
                    .first()
                    .map(|story| p().attr("lang", lang).text(story.clone())),
            );
        }
        let place = vec![
            aside("period", category_name(t, project.category)),
            aside("muted", &project.technologies.join(", ")),
        ];
        entry(place, link(project), texts)
    });
    let others = others.into_iter().map(|project| {
        let text = project.translations.best(ctx.locale).map(|(shown, text)| {
            p().attr("lang", shown.code())
                .text(text.description.clone())
        });
        li().child(link(project)).children(text)
    });
    div()
        .child(ul().class("entries").children(main))
        .child(p().class("eyebrow also").text(t.also))
        .child(ul().class("brief").children(others))
}

/// Les derniers articles, avec leur résumé.
pub fn articles(ctx: &Ctx<'_>) -> Element {
    let items = ctx
        .content
        .articles
        .iter()
        .take(RECENT)
        .filter_map(|article| {
            let (shown, text) = article.meta.translations.best(ctx.locale)?;
            let link = a()
                .href(ctx.link(&Route::Article(article.slug.clone())))
                .text(text.title.clone());
            let summary = p().text(text.description.clone());
            Some(
                li().attr("lang", shown.code())
                    .child(el("h3").child(link))
                    .child(summary),
            )
        });
    ul().class("brief").children(items)
}
