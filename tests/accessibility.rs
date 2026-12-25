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

/// Les variables des thèmes sombre et clair.
fn themes() -> [Colors; 2] {
    let css = style("tokens.css");
    let (dark, light) = css.split_once("[data-theme=\"light\"]").unwrap();
    let block = |text: &str| {
        let (_, after) = text.split_once('{').unwrap();
        after.split_once('}').unwrap().0.to_owned()
    };
    let dark = variables(&block(dark));
    let mut both = dark.clone();
    both.extend(variables(&block(light)));
    [dark, both]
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
        for background in ["bg", "surface", "surface-strong"] {
            for (color, minimum) in [
                ("text", 4.5),
                ("muted", 4.5),
                ("link", 4.5),
                ("tok-keyword", 4.5),
                ("tok-string", 4.5),
                ("tok-number", 4.5),
                ("tok-comment", 4.5),
                ("focus", 3.0),
                ("control-border", 3.0),
            ] {
                let ratio = contrast(theme, color, background);
                assert!(ratio >= minimum, "{color} sur {background} : {ratio:.2}");
            }
        }
    }
}

#[test]
fn the_brand_colors_are_those_requested() {
    let [dark, _] = themes();
    assert_eq!(dark["graphite"], "#090a10");
    assert_eq!(dark["violet"], "#8b5cf6");
    assert_eq!(dark["blue"], "#38bdf8");
    assert_eq!(dark["bg"], "var(--graphite)");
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
