//! Ce qui se vérifie sans navigateur : contrastes, focus, mouvement et structure.
//! Les titres, labels et textes alternatifs sont contrôlés par `validator`.

mod common;

use std::collections::BTreeMap;

use portfolio_build::project_root;
use portfolio_core::SiteConfig;

type Colors = BTreeMap<String, String>;

fn style(name: &str) -> String {
    std::fs::read_to_string(project_root().join("styles").join(name)).unwrap()
}

/// Les variables d'un bloc CSS.
fn variables(block: &str) -> Colors {
    block
        .split(';')
        .filter_map(|line| line.trim().strip_prefix("--")?.split_once(':'))
        .map(|(name, value)| (name.trim().to_owned(), value.trim().to_owned()))
        .collect()
}

/// Les variables du thème d'ouverture, clair, puis du thème sombre.
fn themes() -> [Colors; 2] {
    let css = style("tokens.css");
    let (light, dark) = css.split_once("[data-theme=\"dark\"]").unwrap();
    let block = |text: &str| {
        let (_, after) = text.split_once('{').unwrap();
        after.split_once('}').unwrap().0.to_owned()
    };
    let light = variables(&block(light));
    let mut both = light.clone();
    both.extend(variables(&block(dark)));
    [light, both]
}

fn luminance(theme: &Colors, name: &str) -> f64 {
    let mut value = theme[name].as_str();
    while let Some(other) = value.strip_prefix("var(--") {
        value = &theme[other.trim_end_matches(')')];
    }
    let hex = value.strip_prefix('#').unwrap();
    assert_eq!(hex.len(), 6, "{name}");
    let channel = |at: usize| {
        let c = f64::from(u8::from_str_radix(&hex[at..at + 2], 16).unwrap()) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(0) + 0.7152 * channel(2) + 0.0722 * channel(4)
}

fn contrast(theme: &Colors, a: &str, b: &str) -> f64 {
    let (a, b) = (luminance(theme, a), luminance(theme, b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn both_themes_have_sufficient_contrast() {
    for theme in &themes() {
        let check = |color: &str, background: &str, minimum: f64| {
            let ratio = contrast(theme, color, background);
            assert!(ratio >= minimum, "{color} sur {background} : {ratio:.2}");
        };
        for background in ["bg", "surface", "surface-strong"] {
            for color in ["text", "text-soft", "muted", "link"] {
                check(color, background, 4.5);
            }
            check("focus", background, 3.0);
            check("control-border", background, 3.0);
        }
        // Les blocs de code et le pied de page restent sombres dans les deux thèmes.
        for color in [
            "code-fg",
            "code-muted",
            "tok-keyword",
            "tok-string",
            "tok-number",
            "tok-comment",
            "footer-accent",
        ] {
            check(color, "code", 4.5);
        }
        for color in ["footer-fg", "footer-muted", "footer-accent"] {
            check(color, "footer", 4.5);
        }
        check("on-accent", "accent-fill", 4.5);
        check("text-soft", "accent-soft", 4.5);
        check("accent", "bg", 3.0);
    }
}

/// Les couleurs relevées sur https://maxlestage.github.io/RYVEX/fr/.
#[test]
fn the_site_opens_with_the_ryvex_colors() {
    let [light, _] = themes();
    for (name, value) in [
        ("bg", "#f5f3ee"),
        ("surface", "#fbfaf7"),
        ("surface-strong", "#ebe8e0"),
        ("text", "#121212"),
        ("muted", "#5f5c55"),
        ("accent", "#e4500e"),
        ("link", "#b23d07"),
        ("code", "#141414"),
        ("footer", "#121212"),
    ] {
        assert_eq!(light[name], value, "{name}");
    }
}

#[test]
fn the_dark_theme_keeps_the_requested_colors() {
    let [_, dark] = themes();
    assert_eq!(dark["graphite"], "#090a10");
    assert_eq!(dark["violet"], "#8b5cf6");
    assert_eq!(dark["blue"], "#38bdf8");
    assert_eq!(dark["bg"], "var(--graphite)");
    assert_eq!(dark["accent"], "var(--violet)");
    assert_eq!(dark["focus"], "var(--blue)");
}

#[test]
fn focus_and_reduced_motion_are_styled() {
    let css: String = [
        "global.css",
        "layout.css",
        "components.css",
        "animations.css",
    ]
    .into_iter()
    .map(style)
    .collect();
    assert!(css.contains(":focus-visible"));
    assert!(css.contains("prefers-reduced-motion"));
}

/// Le script révèle exactement ce que le style décale : rien ne reste hors de sa place.
#[test]
fn everything_shifted_is_revealed() {
    let css = style("animations.css");
    let script = std::fs::read_to_string(project_root().join("public/motion.js")).unwrap();
    let between = |text: &str, start: &str, end: &str| -> Vec<String> {
        let list = text.split_once(start).unwrap().1.split_once(end).unwrap().0;
        list.split(',')
            .map(|item| item.trim().trim_matches('"').to_owned())
            .filter(|item| !item.is_empty())
            .collect()
    };
    let shifted = between(&css, ".motion :is(", "):not(.seen)");
    assert!(shifted.len() > 10);
    assert_eq!(shifted, between(&script, "const REVEAL = [", "].join()"));
}

#[tokio::test]
async fn every_page_can_be_skipped_to_its_content() {
    let (out, report) = common::export("accessibility", SiteConfig::default()).await;
    for path in &report.pages {
        let file = out.join(path.trim_start_matches('/')).join("index.html");
        let html = std::fs::read_to_string(file).unwrap();
        assert!(html.contains("href=\"#main\""), "{path}");
        assert!(html.contains("id=\"main\""), "{path}");
        assert!(html.contains("popovertarget=\"mobile-menu\""), "{path}");
    }
}
