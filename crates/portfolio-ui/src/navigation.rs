//! Les liens de navigation, le menu mobile et le fil d'Ariane.

use paquets::prelude::*;
use portfolio_core::{Route, Section};
use portfolio_seo::structured_data::trail;

use crate::header::language_switcher;
use crate::layout::Ctx;

/// L'identifiant du menu mobile, ouvert par le bouton de l'en-tête.
pub const MENU_ID: &str = "mobile-menu";

/// Les sections de la navigation principale.
pub const MAIN: [Section; 6] = [
    Section::Home,
    Section::About,
    Section::Projects,
    Section::Technologies,
    Section::Journal,
    Section::Contact,
];

/// Les sections accessibles depuis le menu mobile et le pied de page.
pub const SECONDARY: [Section; 3] = [Section::Ecosystem, Section::Career, Section::Legal];

/// La section à laquelle la page appartient.
fn current(route: &Route) -> Option<Section> {
    match route {
        Route::Section(section) => Some(*section),
        Route::Project(_) => Some(Section::Projects),
        Route::Article(_) => Some(Section::Journal),
        Route::Offline | Route::NotFound => None,
    }
}

/// Une liste de liens vers des sections, la section courante signalée.
pub fn section_links(ctx: &Ctx<'_>, sections: &[Section]) -> Element {
    ul().children(sections.iter().map(|&section| {
        let mut link = a()
            .href(ctx.section_link(section))
            .text(ctx.section_name(section));
        if *ctx.route == Route::Section(section) {
            link = link.attr("aria-current", "page");
        } else if current(ctx.route) == Some(section) {
            link = link.attr("aria-current", "true");
        }
        li().child(link)
    }))
}

/// Les liens de la navigation principale.
pub fn main_links(ctx: &Ctx<'_>) -> Element {
    section_links(ctx, &MAIN)
}

/// `MobileNavigation` : un popover natif. Le navigateur gère Échap, le clic en
/// dehors et le retour du focus sur le bouton.
pub fn mobile_navigation(ctx: &Ctx<'_>) -> Element {
    let head = div()
        .class("menu-head")
        .child(
            p().class("brand")
                .text("MAXIME")
                .child(span().class("brand-last").text(" LESTAGE")),
        )
        .child(
            button()
                .class("menu-close")
                .attr("type", "button")
                .attr("popovertarget", MENU_ID)
                .attr("popovertargetaction", "hide")
                .text(ctx.t().close_menu),
        );
    let foot = div()
        .class("menu-foot")
        .child(p().class("eyebrow").text(ctx.t().language))
        .child(language_switcher(ctx, "languages big"));
    nav()
        .class("mobile-nav")
        .id(MENU_ID)
        .attr("popover", "auto")
        .attr("aria-label", ctx.t().menu)
        .child(head)
        .child(main_links(ctx))
        .child(section_links(ctx, &SECONDARY))
        .child(foot)
}

/// Le fil d'Ariane, absent de l'accueil.
pub fn breadcrumb(ctx: &Ctx<'_>) -> Option<Element> {
    let trail = trail(ctx.content, ctx.route, ctx.locale);
    let last = trail.len().checked_sub(1)?;
    let items: Vec<Element> = trail
        .into_iter()
        .enumerate()
        .map(|(i, (name, path))| {
            if i == last {
                li().child(span().attr("aria-current", "page").text(name))
            } else {
                li().child(a().href(ctx.site.href(&path)).text(name))
            }
        })
        .collect();
    Some(
        nav()
            .class("container breadcrumb")
            .attr("aria-label", ctx.t().breadcrumb)
            .child(ol().children(items)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_is_reachable() {
        for section in Section::ALL {
            let count = MAIN
                .iter()
                .chain(&SECONDARY)
                .filter(|s| **s == section)
                .count();
            assert_eq!(count, 1, "{section:?}");
        }
    }
}
