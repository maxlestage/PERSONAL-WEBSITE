//! Le contenu de l'accueil, sous la présentation principale.

use paquets::prelude::*;
use portfolio_content::{Project, Step};
use portfolio_core::{Route, Section};

use super::hero::marquee;
use super::technology::badges;
use super::timeline::timeline_summary;
use super::{block, paragraphs};
use crate::cards::{article_grid, project_grid};
use crate::layout::Ctx;

/// Les technologies de l'accueil.
const TECHNOLOGIES: [&str; 6] = [
    "Rust",
    "RYTHME",
    "Paquets",
    "WebAssembly",
    "Linux",
    "Compilers",
];

/// Le nombre de projets en cartes. Les autres suivent dans un tableau.
const SELECTED: usize = 4;

/// Le nombre de postes et d'articles repris sur l'accueil.
const RECENT: usize = 3;

/// Le bandeau des technologies, puis l'essentiel de chaque page.
pub fn home_content(ctx: &Ctx<'_>) -> Element {
    let details = div()
        .class("container")
        .child(presentation(ctx))
        .child(selected_projects(ctx))
        .child(other_projects(ctx))
        .child(career(ctx))
        .child(technologies(ctx))
        .child(journal(ctx))
        .child(shortcuts(ctx));
    div().child(marquee(&TECHNOLOGIES)).child(details)
}

/// Le bouton qui mène à la page complète.
fn more(ctx: &Ctx<'_>, section: Section, label: &'static str) -> Element {
    let link = a().class("button").href(ctx.section_link(section));
    p().class("more").child(link.text(label))
}

/// Le profil et les informations clés, repris du CV.
fn presentation(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let cv = &ctx.content.cv;
    let mut texts = vec![cv.summary.get(ctx.locale).to_owned()];
    if let Some(note) = cv.notes.first() {
        texts.push(note.get(ctx.locale).to_owned());
    }
    // La première phrase du profil est déjà l'accroche de la page.
    if let Some(text) = ctx.content.profile.translations.exact(ctx.locale) {
        texts.extend(text.intro.iter().skip(1).cloned());
    }

    let row = |label: &str, value: String| {
        let term = el("dt").text(label.to_owned());
        div().child(term).child(el("dd").text(value))
    };
    let mut rows = vec![row(t.job, cv.title.get(ctx.locale).to_owned())];
    if let Some(place) = cv.facts.first() {
        let value = place.text.get(ctx.locale).to_owned();
        rows.push(row(place.name.get(ctx.locale), value));
    }
    let latest = [
        (t.latest_position, &cv.experiences),
        (t.education, &cv.education),
    ];
    for (label, steps) in latest {
        if let Some(step) = steps.first() {
            rows.push(row(label, step_line(ctx, step)));
        }
    }
    let names = cv.languages.iter().map(|l| l.name.get(ctx.locale));
    let languages: Vec<&str> = names.collect();
    rows.push(row(t.spoken_languages, languages.join(", ")));

    let content = div()
        .class("cv-profile")
        .child(paragraphs(&texts))
        .child(el("dl").class("facts").children(rows));
    let link = more(ctx, Section::About, t.more_about);
    block(ctx.section_name(Section::About), content).child(link)
}

/// Un poste ou une formation sur une ligne.
fn step_line(ctx: &Ctx<'_>, step: &Step) -> String {
    let role = step.role.get(ctx.locale);
    let period = step.period.get(ctx.locale);
    format!("{role} · {} · {period}", step.organization)
}

/// Les premiers projets du catalogue, déjà classé par mise en avant.
fn selected_projects(ctx: &Ctx<'_>) -> Element {
    let selection = ctx.content.projects.iter().take(SELECTED);
    section()
        .class("block")
        .child(h2().attr("lang", "en").text("Selected projects"))
        .child(project_grid(ctx, selection, "h3"))
        .child(more(ctx, Section::Projects, ctx.t().all_projects))
}

/// Tous les autres projets, chacun avec sa description et son lien.
fn other_projects(ctx: &Ctx<'_>) -> Element {
    let rows: Vec<Element> = ctx
        .content
        .projects
        .iter()
        .skip(SELECTED)
        .filter_map(|project| project_row(ctx, project))
        .collect();
    let table = el("dl").class("facts").children(rows);
    block(ctx.t().other_projects, table)
}

fn project_row(ctx: &Ctx<'_>, project: &Project) -> Option<Element> {
    let (shown, text) = project.translations.best(ctx.locale)?;
    let link = a()
        .href(ctx.link(&Route::Project(project.slug.clone())))
        .text(project.name.clone());
    let description = el("dd")
        .attr("lang", shown.code())
        .text(text.description.clone());
    let term = el("dt").child(link);
    Some(div().child(term).child(description))
}

/// Les derniers postes, sans leur détail.
fn career(ctx: &Ctx<'_>) -> Element {
    let steps = &ctx.content.cv.experiences;
    let recent = timeline_summary(ctx, &steps[..steps.len().min(RECENT)]);
    let link = more(ctx, Section::Career, ctx.t().full_career);
    block(ctx.section_name(Section::Career), recent).child(link)
}

fn technologies(ctx: &Ctx<'_>) -> Element {
    let title = ctx.section_name(Section::Technologies);
    let link = more(ctx, Section::Technologies, ctx.t().all_technologies);
    block(title, badges(TECHNOLOGIES)).child(link)
}

/// Les derniers articles.
fn journal(ctx: &Ctx<'_>) -> Element {
    let articles = ctx.content.articles.iter().take(RECENT);
    let grid = article_grid(ctx, articles, "h3");
    let link = more(ctx, Section::Journal, ctx.t().all_articles);
    block(ctx.section_name(Section::Journal), grid).child(link)
}

/// Une carte par page à découvrir.
fn shortcuts(ctx: &Ctx<'_>) -> Element {
    let cards = [
        Section::About,
        Section::Career,
        Section::Technologies,
        Section::Ecosystem,
        Section::Journal,
        Section::Contact,
    ]
    .map(|section| {
        let link = a()
            .href(ctx.section_link(section))
            .text(ctx.section_name(section));
        li().class("card")
            .child(el("h3").class("card-title").child(link))
            .child(p().text(ctx.section_lead(section)))
    });
    block(ctx.t().shortcuts, ul().class("grid").children(cards))
}
