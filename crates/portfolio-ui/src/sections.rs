//! Le contenu de chaque page : les neuf sections, les fiches et les messages.

use std::collections::BTreeSet;

use paquets::prelude::*;
use portfolio_content::{Project, ProjectCategory, ProjectStatus};
use portfolio_core::{Route, Section};

use crate::cards::{article_grid, category_name, project_grid, status_name};
use crate::components::article::article_content;
use crate::components::cv::{cv_details, cv_profile, cv_steps};
use crate::components::hero::{hero_section, marquee};
use crate::components::message::{not_found_page, offline_page};
use crate::components::project::project_details;
use crate::components::technology::{badges, technology_grid};
use crate::components::timeline::timeline;
use crate::components::{block, bullets, paragraphs};
use crate::footer::social_links;
use crate::islands::{self, CatalogProps, Choice, EcosystemNode, EcosystemProps};
use crate::layout::{Ctx, unavailable_notice};

/// Le chemin de l'index JSON du catalogue.
pub const CATALOG_INDEX: &str = "/projects.json";

/// Les technologies de l'accueil.
const HOME_TECHNOLOGIES: [&str; 6] = [
    "Rust",
    "RYTHME",
    "Paquets",
    "WebAssembly",
    "Linux",
    "Compilers",
];

/// Le nombre de projets de la sélection d'accueil.
const HOME_PROJECTS: usize = 4;

/// Le contenu de la route, ou `None` s'il n'existe pas.
pub fn content(ctx: &Ctx<'_>) -> Option<Element> {
    match ctx.route {
        Route::Section(section) => match section {
            Section::Home => Some(home(ctx)),
            Section::About => about(ctx),
            Section::Projects => Some(projects(ctx)),
            Section::Technologies => Some(titled(ctx, *section).child(technology_grid(ctx))),
            Section::Ecosystem => Some(ecosystem(ctx)),
            Section::Journal => {
                let grid = article_grid(ctx, &ctx.content.articles, "h2");
                Some(titled(ctx, *section).child(grid))
            }
            Section::Career => Some(career(ctx)),
            Section::Contact => Some(contact(ctx)),
            Section::Legal => Some(legal(ctx)),
        },
        Route::Project(slug) => project_details(ctx, slug),
        Route::Article(slug) => article_content(ctx, slug),
        Route::Offline => Some(offline_page(ctx)),
        Route::NotFound => Some(not_found_page(ctx)),
    }
}

/// Le début d'une section : son titre et sa phrase de présentation.
fn titled(ctx: &Ctx<'_>, section: Section) -> Element {
    div().class("container").child(
        header()
            .class("page-head")
            .child(h1().text(ctx.section_name(section)))
            .child(p().class("lead").text(ctx.section_lead(section))),
    )
}

fn home(ctx: &Ctx<'_>) -> Element {
    let selection = ctx
        .content
        .projects
        .iter()
        .filter(|p| p.featured)
        .take(HOME_PROJECTS);
    let shortcuts = [
        Section::About,
        Section::Ecosystem,
        Section::Journal,
        Section::Contact,
    ]
    .map(|section| {
        li().class("card")
            .child(
                h2().class("card-title").child(
                    a().href(ctx.section_link(section))
                        .text(ctx.section_name(section)),
                ),
            )
            .child(p().text(ctx.section_lead(section)))
    });
    let selected = section()
        .class("block")
        .child(h2().attr("lang", "en").text("Selected projects"))
        .child(project_grid(ctx, selection, "h3"))
        .child(
            p().child(
                a().class("button")
                    .href(ctx.section_link(Section::Projects))
                    .text(ctx.t().all_projects),
            ),
        );
    let details = div()
        .class("container")
        .child(selected)
        .child(block(
            ctx.section_name(Section::Technologies),
            badges(HOME_TECHNOLOGIES),
        ))
        .child(ul().class("grid block").children(shortcuts));
    div()
        .child(hero_section(ctx))
        .child(marquee(&HOME_TECHNOLOGIES))
        .child(details)
}

fn about(ctx: &Ctx<'_>) -> Option<Element> {
    let t = ctx.t();
    let (shown, text) = ctx.content.profile.translations.best(ctx.locale)?;
    let cv = &ctx.content.cv;
    let interests = cv.interests.iter().map(|i| i.get(ctx.locale));
    let part = |title: &str, content: Element| {
        block(title, div().attr("lang", shown.code()).child(content))
    };
    Some(
        titled(ctx, Section::About)
            .children(unavailable_notice(ctx, shown))
            .child(
                div()
                    .attr("lang", shown.code())
                    .child(
                        p().class("eyebrow")
                            .text(format!("{} · {}", ctx.content.profile.name, text.role)),
                    )
                    .child(paragraphs(&text.intro)),
            )
            .child(block(t.profile, cv_profile(ctx)))
            .child(part(t.approach, paragraphs(&text.approach)))
            .child(part(t.philosophy, paragraphs(&text.philosophy)))
            .child(part(t.goals, bullets(&text.goals)))
            .child(block(t.strengths, cv_details(ctx, &cv.strengths)))
            .child(block(t.spoken_languages, cv_details(ctx, &cv.languages)))
            .child(block(t.interests, badges(interests))),
    )
}

fn career(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let cv = &ctx.content.cv;
    let other = cv_steps(ctx, &cv.other_experiences);
    titled(ctx, Section::Career)
        .child(block(t.experience, cv_steps(ctx, &cv.experiences)))
        .child(block(t.education, cv_steps(ctx, &cv.education)))
        .child(block(t.milestones, timeline(ctx)))
        .child(block(t.other_experience, other))
}

fn projects(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let all = || (String::new(), t.all.to_owned());
    let technologies: BTreeSet<&String> = ctx
        .content
        .projects
        .iter()
        .flat_map(|p| &p.technologies)
        .collect();
    let choice = |id: &str, label: &str, options: Vec<(String, String)>| Choice {
        id: id.to_owned(),
        label: label.to_owned(),
        options,
    };
    let props = CatalogProps {
        search: t.search.to_owned(),
        choices: vec![
            choice(
                "technology",
                t.technology,
                std::iter::once(all())
                    .chain(technologies.into_iter().map(|n| (n.clone(), n.clone())))
                    .collect(),
            ),
            choice(
                "category",
                t.category,
                std::iter::once(all())
                    .chain(
                        ProjectCategory::ALL
                            .map(|c| (c.key().to_owned(), category_name(t, c).to_owned())),
                    )
                    .collect(),
            ),
            choice(
                "status",
                t.status,
                std::iter::once(all())
                    .chain(
                        ProjectStatus::ALL
                            .map(|s| (s.key().to_owned(), status_name(t, s).to_owned())),
                    )
                    .collect(),
            ),
            choice(
                "sort",
                t.sort,
                vec![
                    ("featured".to_owned(), t.sort_featured.to_owned()),
                    ("name".to_owned(), t.sort_name.to_owned()),
                ],
            ),
        ],
    };
    let count = ctx.content.projects.len().to_string();
    let index = format!("{}?v={}", ctx.site.href(CATALOG_INDEX), ctx.version);
    titled(ctx, Section::Projects)
        .child(island("catalog", json(&props), islands::catalog))
        .child(
            p().class("muted")
                .id("catalog-count")
                .attr("role", "status")
                .attr("data-template", t.results)
                .text(t.results.replace("{}", &count)),
        )
        .child(
            p().class("notice")
                .id("catalog-empty")
                .attr("hidden", "")
                .text(t.no_results),
        )
        .child(
            project_grid(ctx, &ctx.content.projects, "h2")
                .id("project-list")
                .attr("data-index", index),
        )
}

fn ecosystem(ctx: &Ctx<'_>) -> Element {
    let projects = &ctx.content.projects;
    // Une relation vaut dans les deux sens, même déclarée d'un seul côté.
    let linked =
        |a: &Project, b: &Project| a.related.contains(&b.slug) || b.related.contains(&a.slug);
    let nodes = projects
        .iter()
        .map(|project| EcosystemNode {
            name: project.name.clone(),
            description: project
                .translations
                .best(ctx.locale)
                .map(|(_, text)| text.description.clone())
                .unwrap_or_default(),
            href: ctx.link(&Route::Project(project.slug.clone())),
            related: projects
                .iter()
                .enumerate()
                .filter(|(_, other)| linked(project, other))
                .map(|(i, _)| i)
                .collect(),
        })
        .collect();
    let props = EcosystemProps {
        label: ctx.section_name(Section::Ecosystem).to_owned(),
        related_label: ctx.t().related_projects.to_owned(),
        nodes,
    };
    let families: Vec<Element> = ProjectCategory::ALL
        .into_iter()
        .filter_map(|category| {
            let family: Vec<&Project> =
                projects.iter().filter(|p| p.category == category).collect();
            (!family.is_empty()).then(|| {
                block(
                    category_name(ctx.t(), category),
                    project_grid(ctx, family, "h3"),
                )
            })
        })
        .collect();
    titled(ctx, Section::Ecosystem)
        .child(island("ecosystem", json(&props), islands::ecosystem))
        .children(families)
}

fn contact(ctx: &Ctx<'_>) -> Element {
    let email = ctx.content.profile.email.as_ref().map(|email| {
        block(
            ctx.t().email,
            p().child(a().href(format!("mailto:{email}")).text(email.clone())),
        )
    });
    titled(ctx, Section::Contact)
        .child(social_links(ctx))
        .children(email)
}

fn legal(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let parts = [
        (t.legal_notice, t.legal_notice_text),
        (t.privacy, t.privacy_text),
        (t.credits, t.credits_text),
        (t.licenses, t.licenses_text),
    ];
    titled(ctx, Section::Legal)
        .children(parts.map(|(title, text)| block(title, p().class("prose").text(text))))
}

/// Les props d'un îlot. Ces structures de textes se sérialisent toujours.
fn json<T: serde::Serialize>(props: &T) -> String {
    serde_json::to_string(props).unwrap_or_default()
}
