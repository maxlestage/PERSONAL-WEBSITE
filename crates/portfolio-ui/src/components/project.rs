//! `ProjectDetails` : la page complète d'un projet.

use paquets::prelude::*;
use portfolio_content::Project;
use portfolio_content::projects::ProjectImage;

use super::technology::badges;
use super::{block, bullets, date, paragraphs};
use crate::cards::{category_name, project_grid, project_logo, status_name};
use crate::layout::{Ctx, external_link, unavailable_notice};

/// La fiche d'un projet, ou `None` s'il n'existe pas.
pub fn project_details(ctx: &Ctx<'_>, slug: &str) -> Option<Element> {
    let t = ctx.t();
    let project = ctx.content.project(slug)?;
    let (shown, text) = project.translations.best(ctx.locale)?;

    let head = header()
        .class("page-head project-head")
        .child(project_logo(ctx, project, "80"))
        .child(h1().text(project.name.clone()))
        .child(
            p().class("lead")
                .attr("lang", shown.code())
                .text(text.description.clone()),
        )
        .child(
            div()
                .attr("lang", shown.code())
                .child(badges(text.tags.iter().map(String::as_str))),
        );
    let story = div()
        .class("project-story")
        .attr("lang", shown.code())
        .child(paragraphs(&text.story));
    let details = |title: &str, content: Element| {
        block(title, div().attr("lang", shown.code()).child(content))
    };
    let related: Vec<&Project> = project
        .related
        .iter()
        .filter_map(|slug| ctx.content.project(slug))
        .collect();
    let related = (!related.is_empty())
        .then(|| block(t.related_projects, project_grid(ctx, related, "h3")));

    Some(
        el("article")
            .class("container")
            .children(unavailable_notice(ctx, shown))
            .child(head)
            .child(facts(ctx, project))
            .child(story)
            .child(details(
                t.problem,
                p().class("prose").text(text.problem.clone()),
            ))
            .child(details(t.goals, bullets(&text.goals)))
            .child(details(t.architecture, bullets(&text.architecture)))
            .child(details(t.features, bullets(&text.features)))
            .child(block(t.gallery, gallery(ctx, &project.images)))
            .children(related),
    )
}

/// L'état, la date, les technologies et les liens du projet.
fn facts(ctx: &Ctx<'_>, project: &Project) -> Element {
    let t = ctx.t();
    let github = ctx.repositories.get(&project.slug);
    // Les dates ISO se comparent comme des textes : la plus récente l'emporte.
    let updated = project
        .updated
        .as_deref()
        .into_iter()
        .chain(github.map(|r| r.updated.as_str()))
        .max();
    let updated = match updated {
        Some(value) => date(value),
        None => span().text(t.unknown),
    };
    // À défaut d'adresse renseignée, celle que GitHub a confirmée à la génération.
    let repository = project
        .repository
        .clone()
        .or_else(|| github.map(|r| r.url.clone()));
    let link = |url: &Option<String>, label: &str| match url {
        Some(url) => external_link(ctx, url, label),
        None => span().text(t.unknown),
    };
    let row = |name: &'static str, value: Element| {
        div()
            .child(el("dt").text(name))
            .child(el("dd").child(value))
    };
    let mut rows = vec![
        row(
            t.status,
            span()
                .class("status")
                .attr("data-status", project.status.key())
                .text(status_name(t, project.status)),
        ),
        row(
            t.category,
            span().text(category_name(t, project.category)),
        ),
        row(t.updated, updated),
        row(
            t.sections[3],
            badges(project.technologies.iter().map(String::as_str)),
        ),
        row(t.repository, link(&repository, "GitHub")),
        row(
            t.documentation,
            link(&project.documentation, t.documentation),
        ),
    ];
    if project.website.is_some() {
        rows.push(row(t.website, link(&project.website, t.website)));
    }
    // Seulement ce que GitHub a déclaré à la génération.
    if let Some(repository) = github {
        let stars = repository.stars.map(|n| format!("★ {n}"));
        let language = repository.language.clone();
        let declared: Vec<String> = language.into_iter().chain(stars).collect();
        if !declared.is_empty() {
            rows.push(row("GitHub", span().text(declared.join(" · "))));
        }
    }
    el("dl").class("facts").children(rows)
}

fn gallery(ctx: &Ctx<'_>, images: &[ProjectImage]) -> Element {
    if images.is_empty() {
        return p().class("muted").text(ctx.t().gallery_empty);
    }
    let figures: Vec<Element> = images
        .iter()
        .filter_map(|image| {
            let (shown, alt) = image.alt.best(ctx.locale)?;
            let src = ctx.site.href(&format!("/assets/images/{}", image.file));
            Some(
                el("figure").attr("lang", shown.code()).child(
                    img()
                        .attr("src", src)
                        .attr("alt", alt.clone())
                        .attr("width", image.width.to_string())
                        .attr("height", image.height.to_string())
                        .attr("loading", "lazy")
                        .attr("decoding", "async"),
                ),
            )
        })
        .collect();
    div().class("gallery").children(figures)
}
