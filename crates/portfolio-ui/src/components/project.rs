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
    let related =
        (!related.is_empty()).then(|| block(t.related_projects, project_grid(ctx, related, "h3")));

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
    // GitHub ne donne que la date : ni le dépôt ni ses chiffres ne sont affichés.
    let github = ctx.repositories.get(&project.slug);
    // Les dates ISO se comparent comme des textes : la plus récente l'emporte.
    let updated = project
        .updated
        .as_deref()
        .into_iter()
        .chain(github.map(|r| r.updated.as_str()))
        .max();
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
        row(t.category, span().text(category_name(t, project.category))),
        row(
            t.sections[3],
            badges(project.technologies.iter().map(String::as_str)),
        ),
    ];
    if let Some(updated) = updated {
        rows.push(row(t.updated, date(updated)));
    }
    // Seulement les sites : une adresse absente n'a pas de ligne.
    let sites = [
        (t.website, &project.website),
        (t.documentation, &project.documentation),
    ];
    for (name, url) in sites {
        if let Some(url) = url {
            rows.push(row(name, external_link(ctx, url, &site_name(url))));
        }
    }
    el("dl").class("facts").children(rows)
}

/// L'adresse d'un site telle qu'on la lit : sans `https://` ni barre finale.
fn site_name(url: &str) -> String {
    let name = url.trim_start_matches("https://");
    name.trim_end_matches('/').to_owned()
}

fn gallery(ctx: &Ctx<'_>, images: &[ProjectImage]) -> Element {
    if images.is_empty() {
        return p().class("muted").text(ctx.t().gallery_empty);
    }
    let figures: Vec<Element> = images
        .iter()
        .filter_map(|image| {
            let (shown, alt) = image.alt.best(ctx.locale)?;
            let (_, file) = image.file.best(ctx.locale)?;
            let src = ctx.site.href(&format!("/assets/images/{file}"));
            let shape = if image.height > image.width {
                "phone"
            } else {
                "wide"
            };
            Some(
                el("figure").class(shape).attr("lang", shown.code()).child(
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
