//! `ArticleContent` : un article du journal et son sommaire.

use paquets::prelude::*;
use portfolio_content::Article;
use portfolio_content::articles::{Heading, render};

use super::technology::badges;
use super::{block, date};
use crate::cards::article_grid;
use crate::layout::{Ctx, unavailable_notice};

/// Un article complet, ou `None` s'il n'existe pas.
pub fn article_content(ctx: &Ctx<'_>, slug: &str) -> Option<Element> {
    let t = ctx.t();
    let article = ctx.content.article(slug)?;
    let (shown, text) = article.meta.translations.best(ctx.locale)?;
    let body = article.bodies.exact(shown)?;
    // Le corps a déjà été validé au chargement des contenus.
    let body = render(slug, body, ctx.site).ok()?;

    let mut dates = p()
        .class("muted")
        .child(span().text(format!("{} ", t.published)))
        .child(date(&article.meta.published));
    if let Some(updated) = &article.meta.updated {
        dates = dates
            .child(span().text(format!(" · {} : ", t.updated)))
            .child(date(updated));
    }
    let head = header()
        .class("page-head")
        .child(
            p().class("eyebrow")
                .attr("lang", shown.code())
                .text(text.category.clone()),
        )
        .child(h1().attr("lang", shown.code()).text(text.title.clone()))
        .child(
            p().class("lead")
                .attr("lang", shown.code())
                .text(text.description.clone()),
        )
        .child(dates);
    let tags = div()
        .class("article-tags")
        .child(p().class("eyebrow").text(t.tags))
        .child(badges(text.tags.iter().map(String::as_str)));
    let related: Vec<&Article> = article
        .meta
        .related
        .iter()
        .filter_map(|slug| ctx.content.article(slug))
        .collect();
    let related = (!related.is_empty())
        .then(|| block(t.related_articles, article_grid(ctx, related, "h3")));

    Some(
        el("article")
            .class("container article")
            .children(unavailable_notice(ctx, shown))
            .child(head)
            .children(contents(ctx, &body.headings))
            .child(
                div()
                    .class("prose article-body")
                    .attr("lang", shown.code())
                    // HTML produit par `render`, qui échappe tout HTML brut.
                    .html(body.html),
            )
            .child(tags)
            .children(related),
    )
}

/// Le sommaire, absent d'un article sans intertitre.
fn contents(ctx: &Ctx<'_>, headings: &[Heading]) -> Option<Element> {
    if headings.is_empty() {
        return None;
    }
    let items: Vec<Element> = headings
        .iter()
        .map(|heading| {
            li().attr("data-level", heading.level.to_string()).child(
                a().href(format!("#{}", heading.id))
                    .text(heading.text.clone()),
            )
        })
        .collect();
    Some(
        nav()
            .class("contents")
            .attr("aria-label", ctx.t().contents)
            .child(p().class("eyebrow").text(ctx.t().contents))
            .child(ol().children(items)),
    )
}
