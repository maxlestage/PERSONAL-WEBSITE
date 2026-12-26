//! Le contenu de l'accueil, sous la présentation principale.

use paquets::prelude::*;
use portfolio_content::{Project, Step};
use portfolio_core::{Route, Section};
use portfolio_i18n::Locale;

use super::cv::cv_details;
use super::hero::marquee;
use super::technology::badges;
use super::timeline::timeline_summary;
use super::{block, bullets, paragraphs};
use crate::cards::{article_grid, project_grid};
use crate::footer::social_links;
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
    let t = ctx.t();
    let name = |section| ctx.section_name(section);
    // Chaque partie avec son ancre et son titre : le sommaire ne peut pas en oublier.
    let parts = [
        ("profil", name(Section::About), presentation(ctx)),
        ("approche", t.approach, approach(ctx)),
        ("projets", name(Section::Projects), selected_projects(ctx)),
        ("autres-projets", t.other_projects, other_projects(ctx)),
        ("parcours", name(Section::Career), career(ctx)),
        ("formation", t.education, education(ctx)),
        (
            "atouts",
            t.strengths,
            cv_details(ctx, &ctx.content.cv.strengths),
        ),
        (
            "technologies",
            name(Section::Technologies),
            technologies(ctx),
        ),
        ("journal", name(Section::Journal), journal(ctx)),
        ("contact", t.write_to_me, contact(ctx)),
        ("plan", t.shortcuts, shortcuts(ctx)),
    ];
    let summary = parts.iter().map(|(id, title, _)| {
        let link = a().href(format!("#{id}")).text((*title).to_owned());
        li().child(link)
    });
    let summary = nav()
        .class("home-summary")
        .attr("aria-label", t.on_this_page)
        .child(p().class("eyebrow").text(t.on_this_page))
        .child(ul().children(summary));
    let details = div()
        .class("container")
        .child(figures(ctx))
        .child(summary)
        .children(parts.map(|(id, title, content)| block(title, content).id(id)));
    div().child(marquee(&TECHNOLOGIES)).child(details)
}

/// Quelques nombres, tous comptés dans les contenus publiés.
fn figures(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let content = ctx.content;
    let technologies = content.technologies.iter().map(|g| g.items.len()).sum();
    let linked = |count: usize, section: Section, label: &str| {
        let link = a().href(ctx.section_link(section)).text(label.to_owned());
        (count, el("dt").child(link))
    };
    let languages = el("dt")
        .text(t.site_languages)
        .child(span().class("muted").text(t.site_languages_list));
    let rows = [
        linked(
            content.projects.len(),
            Section::Projects,
            ctx.section_name(Section::Projects),
        ),
        linked(content.cv.experiences.len(), Section::Career, t.positions),
        linked(
            technologies,
            Section::Technologies,
            ctx.section_name(Section::Technologies),
        ),
        (Locale::ALL.len(), languages),
    ]
    .map(|(count, term)| div().child(term).child(el("dd").text(count.to_string())));
    el("dl")
        .class("figures")
        .attr("aria-label", t.at_a_glance)
        .children(rows)
}

/// Une partie de l'accueil suivie de son bouton.
fn with_more(content: Element, link: Element) -> Element {
    div().child(content).child(link)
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
    with_more(content, link)
}

/// La façon de travailler et ce qu'elle vise, reprises du profil.
fn approach(ctx: &Ctx<'_>) -> Element {
    let Some((shown, text)) = ctx.content.profile.translations.best(ctx.locale) else {
        return div();
    };
    div()
        .class("columns")
        .attr("lang", shown.code())
        .child(paragraphs(
            &[&text.approach[..], &text.philosophy[..]].concat(),
        ))
        .child(bullets(&text.goals))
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
    let link = more(ctx, Section::Projects, ctx.t().all_projects);
    with_more(project_grid(ctx, selection, "h3"), link)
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
    el("dl").class("facts").children(rows)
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
    with_more(recent, link)
}

/// Les formations, sans leur détail.
fn education(ctx: &Ctx<'_>) -> Element {
    timeline_summary(ctx, &ctx.content.cv.education)
}

fn technologies(ctx: &Ctx<'_>) -> Element {
    let link = more(ctx, Section::Technologies, ctx.t().all_technologies);
    with_more(badges(TECHNOLOGIES), link)
}

/// Les derniers articles.
fn journal(ctx: &Ctx<'_>) -> Element {
    let articles = ctx.content.articles.iter().take(RECENT);
    let grid = article_grid(ctx, articles, "h3");
    let link = more(ctx, Section::Journal, ctx.t().all_articles);
    with_more(grid, link)
}

/// Les moyens publics de contact, sans quitter l'accueil.
fn contact(ctx: &Ctx<'_>) -> Element {
    let lead = p()
        .class("lead")
        .text(ctx.section_lead(Section::Contact).to_owned());
    let link = more(ctx, Section::Contact, ctx.section_name(Section::Contact));
    with_more(div().child(lead).child(social_links(ctx)), link)
}

/// Une carte par page à découvrir, avec ce que l'on y trouve.
fn shortcuts(ctx: &Ctx<'_>) -> Element {
    let cards = [
        Section::About,
        Section::Projects,
        Section::Ecosystem,
        Section::Career,
        Section::Technologies,
        Section::Journal,
    ]
    .map(|section| {
        let link = a()
            .href(ctx.section_link(section))
            .text(ctx.section_name(section));
        li().class("card")
            .child(el("h3").class("card-title").child(link))
            .child(p().text(ctx.section_lead(section)))
    });
    ul().class("grid").children(cards)
}
