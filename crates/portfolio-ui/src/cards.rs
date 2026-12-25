//! Les cartes de projets et d'articles, et l'index du catalogue.

use paquets::prelude::*;
use portfolio_content::{Article, Content, Project, ProjectCategory, ProjectStatus};
use portfolio_core::Route;
use portfolio_i18n::Texts;

use crate::catalog::Entry;
use crate::components::date;
use crate::components::technology::badges;
use crate::layout::Ctx;

/// Le nom d'une catégorie dans la langue de la page.
pub fn category_name(t: &Texts, category: ProjectCategory) -> &'static str {
    ProjectCategory::ALL
        .iter()
        .position(|c| *c == category)
        .map_or("", |i| t.categories[i])
}

/// Le nom d'un état dans la langue de la page.
pub fn status_name(t: &Texts, status: ProjectStatus) -> &'static str {
    ProjectStatus::ALL
        .iter()
        .position(|s| *s == status)
        .map_or("", |i| t.statuses[i])
}

/// Les projets de l'index JSON lu par la recherche du navigateur.
pub fn catalog_entries(content: &Content) -> Vec<Entry> {
    content
        .projects
        .iter()
        .map(|p| Entry {
            slug: p.slug.clone(),
            name: p.name.clone(),
            category: p.category.key().to_owned(),
            status: p.status.key().to_owned(),
            technologies: p.technologies.clone(),
            featured: p.featured,
            order: p.order,
        })
        .collect()
}

/// Le logo d'un projet. Son nom est toujours écrit à côté : l'image est décorative.
pub fn project_logo(ctx: &Ctx<'_>, project: &Project, size: &'static str) -> Element {
    let src = ctx.site.href(&format!("/assets/logos/{}", project.logo));
    img()
        .class("project-logo")
        .attr("src", src)
        .attr("alt", "")
        .attr("width", size)
        .attr("height", size)
}

/// `ProjectCard` : `heading` est le niveau de titre adapté à la page.
pub fn project_card(ctx: &Ctx<'_>, project: &Project, heading: &'static str) -> Element {
    let link = a()
        .href(ctx.link(&Route::Project(project.slug.clone())))
        .text(project.name.clone());
    let description = project.translations.best(ctx.locale).map(|(shown, text)| {
        p().attr("lang", shown.code())
            .text(text.description.clone())
    });
    li().class("card project-card")
        .id(format!("project-{}", project.slug))
        .child(project_logo(ctx, project, "48"))
        .child(el(heading).class("card-title").child(link))
        .child(
            p().class("eyebrow")
                .attr("lang", "en")
                .text(project.tagline.clone()),
        )
        .children(description)
        .child(
            p().class("status")
                .attr("data-status", project.status.key())
                .text(status_name(ctx.t(), project.status)),
        )
        .child(badges(project.technologies.iter().map(String::as_str)))
}

/// `ProjectGrid` : une grille de cartes.
pub fn project_grid<'a>(
    ctx: &Ctx<'_>,
    projects: impl IntoIterator<Item = &'a Project>,
    heading: &'static str,
) -> Element {
    let cards: Vec<Element> = projects
        .into_iter()
        .map(|project| project_card(ctx, project, heading))
        .collect();
    ul().class("grid").children(cards)
}

/// `ArticleCard` : le résumé d'un article.
pub fn article_card(ctx: &Ctx<'_>, article: &Article, heading: &'static str) -> Option<Element> {
    let (shown, text) = article.meta.translations.best(ctx.locale)?;
    let link = a()
        .href(ctx.link(&Route::Article(article.slug.clone())))
        .text(text.title.clone());
    Some(
        li().class("card article-card")
            .attr("lang", shown.code())
            .child(
                p().class("eyebrow")
                    .child(date(&article.meta.published))
                    .child(span().text(format!(" · {}", text.category))),
            )
            .child(el(heading).class("card-title").child(link))
            .child(p().text(text.description.clone()))
            .child(badges(text.tags.iter().map(String::as_str))),
    )
}

/// Une grille d'articles.
pub fn article_grid<'a>(
    ctx: &Ctx<'_>,
    articles: impl IntoIterator<Item = &'a Article>,
    heading: &'static str,
) -> Element {
    let cards: Vec<Element> = articles
        .into_iter()
        .filter_map(|article| article_card(ctx, article, heading))
        .collect();
    ul().class("grid").children(cards)
}
