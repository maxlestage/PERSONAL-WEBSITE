//! L'en-tête du site, le choix de la langue et celui du thème.

use paquets::prelude::*;
use portfolio_core::Section;
use portfolio_i18n::Locale;

use crate::layout::Ctx;
use crate::navigation::{MENU_ID, main_links};

/// `SiteHeader` : la marque, la navigation et les réglages.
pub fn site_header(ctx: &Ctx<'_>) -> Element {
    let brand = a()
        .class("brand")
        .href(ctx.section_link(Section::Home))
        .text("MAXIME")
        .child(span().class("brand-last").text(" LESTAGE"));
    let menu = button()
        .class("menu-button")
        .attr("type", "button")
        .attr("popovertarget", MENU_ID)
        .text(ctx.t().menu)
        .child(span().attr("aria-hidden", "true").text(" ☰"));
    header().class("site-header").child(
        div()
            .class("container header-row")
            .child(brand)
            .child(
                nav()
                    .class("desktop-nav")
                    .attr("aria-label", ctx.t().nav_label)
                    .child(main_links(ctx)),
            )
            .child(
                div()
                    .class("header-tools")
                    .child(language_switcher(ctx))
                    .child(theme_switcher(ctx))
                    .child(menu),
            ),
    )
}

/// `LanguageSwitcher` : la même page dans chaque langue.
pub fn language_switcher(ctx: &Ctx<'_>) -> Element {
    nav()
        .class("languages")
        .attr("aria-label", ctx.t().language)
        .children(Locale::ALL.map(|locale| {
            let code = locale.code().to_uppercase();
            let link = a()
                .href(ctx.site.href(&ctx.route.path(locale)))
                .attr("lang", locale.code())
                .attr("hreflang", locale.code())
                .attr("aria-label", format!("{code} – {}", locale.name()))
                .text(code);
            if locale == ctx.locale {
                link.attr("aria-current", "true")
            } else {
                link
            }
        }))
}

/// `ThemeSwitcher` : le bouton est relié par `site.js`.
pub fn theme_switcher(ctx: &Ctx<'_>) -> Element {
    button()
        .class("theme-button")
        .attr("type", "button")
        .attr("data-theme-toggle", "")
        .attr("aria-label", ctx.t().theme)
        .child(span().attr("aria-hidden", "true").text("◐"))
}
