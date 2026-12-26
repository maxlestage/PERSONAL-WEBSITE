//! L'en-tête du site, le choix de la langue et celui du thème.

use paquets::prelude::*;
use portfolio_core::Section;
use portfolio_core::config::SITE_NAME;
use portfolio_i18n::Locale;

use crate::layout::Ctx;
use crate::navigation::{MENU_ID, main_links};

/// `SiteHeader` : la marque, la navigation et les réglages.
pub fn site_header(ctx: &Ctx<'_>) -> Element {
    let brand = a()
        .class("brand")
        .href(ctx.section_link(Section::Home))
        .text(SITE_NAME);
    let menu = button()
        .class("menu-button")
        .attr("type", "button")
        .attr("popovertarget", MENU_ID)
        .child(span().class("sr-only").text(ctx.t().menu))
        .child(span().class("menu-icon").attr("aria-hidden", "true"));
    let progress = div().class("progress").attr("aria-hidden", "true");
    header().class("site-header").child(progress).child(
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
                    .child(language_switcher(ctx, "languages"))
                    .child(theme_switcher(ctx))
                    .child(menu),
            ),
    )
}

/// `LanguageSwitcher` : la même page dans chaque langue. Il est dans l'en-tête à
/// partir de la tablette, et dans le menu.
pub fn language_switcher(ctx: &Ctx<'_>, class: &'static str) -> Element {
    div()
        .class(class)
        .attr("role", "group")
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
