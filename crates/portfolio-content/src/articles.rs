//! Le journal : un dossier par article dans `content/articles/`, avec `meta.json` et
//! un fichier Markdown par langue (`fr.md`, `en.md`, `es.md`).

use std::collections::BTreeMap;
use std::path::Path;

use portfolio_core::{Error, Result, SiteConfig, check_external_url};
use portfolio_i18n::Locale;
use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd, html};
use serde::Deserialize;

use crate::projects::check_asset;
use crate::{
    Translations, check_date, check_slug, check_text, check_texts, entries, escape, file_name,
    parse_json, read, unexpected,
};

/// Un article du journal.
#[derive(Clone, Debug)]
pub struct Article {
    pub slug: String,
    pub meta: ArticleMeta,
    /// Le Markdown de chaque langue disponible.
    pub bodies: Translations<String>,
}

/// Les informations d'un article (`meta.json`).
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArticleMeta {
    pub published: String,
    #[serde(default)]
    pub updated: Option<String>,
    #[serde(default)]
    pub related: Vec<String>,
    pub translations: Translations<ArticleText>,
}

/// Les textes d'un article dans une langue, hors corps.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArticleText {
    pub title: String,
    pub description: String,
    pub category: String,
    pub tags: Vec<String>,
}

/// Une entrée du sommaire.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Heading {
    pub level: u8,
    pub id: String,
    pub text: String,
}

/// Un article converti en HTML sûr.
#[derive(Clone, Debug)]
pub struct Rendered {
    pub html: String,
    pub headings: Vec<Heading>,
}

/// Assemble un article et valide ses informations et tous ses corps.
pub fn parse(slug: &str, meta: &str, bodies: Translations<String>) -> Result<Article> {
    check_slug(slug, slug)?;
    let meta: ArticleMeta = parse_json(slug, meta)?;
    check_date(slug, &meta.published)?;
    if let Some(updated) = &meta.updated {
        check_date(slug, updated)?;
        // Les dates ISO se comparent comme des textes.
        if *updated < meta.published {
            return Err(Error::content(slug, "modifié avant d'être publié"));
        }
    }
    if meta.translations.iter().next().is_none() {
        return Err(Error::content(slug, "aucune traduction"));
    }
    for locale in Locale::ALL {
        if meta.translations.exact(locale).is_some() != bodies.exact(locale).is_some() {
            let reason = format!("textes et corps incomplets en {}", locale.code());
            return Err(Error::content(slug, reason));
        }
    }
    for (_, text) in meta.translations.iter() {
        check_text(slug, "title", &text.title)?;
        check_text(slug, "description", &text.description)?;
        check_text(slug, "category", &text.category)?;
        check_texts(slug, "tags", &text.tags)?;
    }
    for (_, body) in bodies.iter() {
        render(slug, body, &SiteConfig::default())?;
    }
    Ok(Article {
        slug: slug.to_owned(),
        meta,
        bodies,
    })
}

/// Lit tous les articles de `dir`, du plus récent au plus ancien.
pub(crate) fn load(dir: &Path) -> Result<Vec<Article>> {
    let mut articles = Vec::new();
    for folder in entries(dir)? {
        if !folder.is_dir() {
            return Err(unexpected(&folder));
        }
        let mut meta = None;
        let mut bodies = Translations {
            fr: None,
            en: None,
            es: None,
        };
        for path in entries(&folder)? {
            match file_name(&path).as_str() {
                "meta.json" => meta = Some(read(&path)?),
                "fr.md" => bodies.fr = Some(read(&path)?),
                "en.md" => bodies.en = Some(read(&path)?),
                "es.md" => bodies.es = Some(read(&path)?),
                _ => return Err(unexpected(&path)),
            }
        }
        let slug = file_name(&folder);
        let Some(meta) = meta else {
            return Err(Error::content(slug, "meta.json manque"));
        };
        articles.push(parse(&slug, &meta, bodies)?);
    }
    articles.sort_by(|a, b| b.meta.published.cmp(&a.meta.published));
    Ok(articles)
}

/// Convertit le Markdown en HTML. Le HTML brut est affiché comme du texte, et les
/// adresses des liens et des images sont vérifiées.
pub fn render(file: &str, markdown: &str, site: &SiteConfig) -> Result<Rendered> {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH;
    let mut events = Parser::new_ext(markdown, options);
    let mut out = Vec::new();
    let mut headings = Vec::new();
    let mut seen = BTreeMap::new();
    while let Some(event) = events.next() {
        match event {
            Event::Start(Tag::Heading { level, .. }) => {
                let level = level as u8;
                if level == 1 {
                    return Err(Error::content(file, "le titre se place dans meta.json"));
                }
                let mut inner = Vec::new();
                let mut text = String::new();
                for event in events.by_ref() {
                    match &event {
                        Event::End(TagEnd::Heading(_)) => break,
                        Event::Text(t) | Event::Code(t) => text.push_str(t),
                        _ => {}
                    }
                    inner.push(safe(file, event, site)?);
                }
                let id = heading_id(&text, &mut seen);
                out.push(Event::Html(format!("<h{level} id=\"{id}\">").into()));
                out.append(&mut inner);
                out.push(Event::Html(format!("</h{level}>\n").into()));
                headings.push(Heading { level, id, text });
            }
            Event::Start(Tag::CodeBlock(kind)) => {
                let language = match kind {
                    CodeBlockKind::Fenced(info) => info.trim().to_owned(),
                    CodeBlockKind::Indented => String::new(),
                };
                let mut code = String::new();
                for event in events.by_ref() {
                    match event {
                        Event::End(TagEnd::CodeBlock) => break,
                        Event::Text(t) => code.push_str(&t),
                        _ => {}
                    }
                }
                out.push(Event::Html(code_block(&code, &language).into()));
            }
            event => out.push(safe(file, event, site)?),
        }
    }
    let mut html = String::new();
    html::push_html(&mut html, out.into_iter());
    Ok(Rendered { html, headings })
}

/// Un événement Markdown sans HTML brut ni adresse dangereuse.
fn safe<'a>(file: &str, event: Event<'a>, site: &SiteConfig) -> Result<Event<'a>> {
    Ok(match event {
        Event::Html(raw) | Event::InlineHtml(raw) => Event::Text(raw),
        Event::Start(Tag::Link {
            link_type,
            dest_url,
            title,
            id,
        }) => Event::Start(Tag::Link {
            link_type,
            dest_url: link(&dest_url, site)?.into(),
            title,
            id,
        }),
        Event::Start(Tag::Image {
            link_type,
            dest_url,
            title,
            id,
        }) => {
            // Seules les images de `assets/images/` sont permises.
            check_asset(file, &dest_url, &["webp", "avif", "svg", "png"])?;
            Event::Start(Tag::Image {
                link_type,
                dest_url: site.href(&format!("/assets/images/{dest_url}")).into(),
                title,
                id,
            })
        }
        event => event,
    })
}

/// Une ancre, un chemin du site (`/fr/…`, placé sous le chemin de base) ou une
/// adresse externe vérifiée.
fn link(url: &str, site: &SiteConfig) -> Result<String> {
    if url.starts_with('#') {
        return Ok(url.to_owned());
    }
    if url.starts_with('/') && !url.starts_with("//") && !url.contains(['\\', ':']) {
        return Ok(site.href(url));
    }
    check_external_url(url)?;
    Ok(url.to_owned())
}

/// L'ancre d'un titre, unique dans l'article.
fn heading_id(text: &str, seen: &mut BTreeMap<String, usize>) -> String {
    let words: Vec<String> = text
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect();
    let base = if words.is_empty() {
        "section".to_owned()
    } else {
        words.join("-")
    };
    let count = seen.entry(base.clone()).or_insert(0);
    *count += 1;
    if *count == 1 {
        base
    } else {
        // Le double tiret ne peut pas venir d'un titre.
        format!("{base}--{count}")
    }
}

fn code_block(code: &str, language: &str) -> String {
    let body = if language == "rust" {
        highlight_rust(code)
    } else {
        escape(code)
    };
    let label = match language {
        "" => "text".to_owned(),
        language => escape(language),
    };
    // `tabindex` : un bloc qui défile doit être accessible au clavier.
    format!(
        "<pre class=\"code\" tabindex=\"0\" data-language=\"{label}\"><code>{body}</code></pre>\n"
    )
}

const KEYWORDS: [&str; 34] = [
    "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "trait", "true", "type", "use", "where", "while",
];

/// Colore le Rust : commentaires, chaînes, nombres et mots-clés.
fn highlight_rust(code: &str) -> String {
    let mut out = String::new();
    let mut rest = code;
    while let Some(first) = rest.chars().next() {
        let (class, length) = if rest.starts_with("//") {
            ("comment", rest.find('\n').unwrap_or(rest.len()))
        } else if first == '"' {
            ("string", string_length(rest))
        } else if first.is_alphanumeric() || first == '_' {
            let length = rest
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            let class = if first.is_ascii_digit() {
                "number"
            } else if KEYWORDS.contains(&&rest[..length]) {
                "keyword"
            } else {
                ""
            };
            (class, length)
        } else {
            ("", first.len_utf8())
        };
        let (token, after) = rest.split_at(length);
        if class.is_empty() {
            out.push_str(&escape(token));
        } else {
            let token = escape(token);
            out.push_str(&format!("<span class=\"tok-{class}\">{token}</span>"));
        }
        rest = after;
    }
    out
}

/// La longueur d'une chaîne, guillemets compris.
fn string_length(text: &str) -> usize {
    let mut escaped = false;
    for (i, c) in text.char_indices().skip(1) {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '"' => return i + 1,
            _ => {}
        }
    }
    text.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn html(markdown: &str) -> String {
        render("test", markdown, &SiteConfig::default())
            .unwrap()
            .html
    }

    #[test]
    fn raw_html_is_shown_as_text() {
        for markdown in ["<script>alert(1)</script>", "a <img src=x onerror=y> b"] {
            let html = html(markdown);
            assert!(
                !html.contains("<script") && !html.contains("<img"),
                "{html}"
            );
            assert!(html.contains("&lt;"), "{html}");
        }
    }

    #[test]
    fn dangerous_links_and_images_are_refused() {
        for markdown in [
            "[x](javascript:alert(1))",
            "[x](//example.com)",
            "[x](http://example.com)",
            "## [x](javascript:alert(1))",
            "![x](../secret.png)",
            "![x](https://example.com/a.png)",
        ] {
            let result = render("test", markdown, &SiteConfig::default());
            assert!(result.is_err(), "{markdown}");
        }
    }

    #[test]
    fn links_and_images_get_the_base_path() {
        let html = html("[p](/fr/projets/) ![Schéma](ssa.svg)");
        assert!(html.contains("href=\"/PERSONAL-WEBSITE/fr/projets/\""));
        assert!(html.contains("src=\"/PERSONAL-WEBSITE/assets/images/ssa.svg\""));
        assert!(html.contains("alt=\"Schéma\""));
    }

    #[test]
    fn headings_have_unique_anchors() {
        let site = SiteConfig::default();
        let page = render("test", "## Le `SSA`\n\n### Suite\n\n## Le SSA\n", &site).unwrap();
        let ids: Vec<&str> = page.headings.iter().map(|h| h.id.as_str()).collect();
        assert_eq!(ids, ["le-ssa", "suite", "le-ssa--2"]);
        assert!(page.html.contains("<h2 id=\"le-ssa\">"));
        assert!(render("test", "# Titre", &site).is_err());
    }

    #[test]
    fn rust_code_is_highlighted_and_escaped() {
        let html = html("```rust\nlet a = \"<b>\"; // é\n```");
        assert!(html.contains("<span class=\"tok-keyword\">let</span>"));
        assert!(html.contains("<span class=\"tok-string\">&quot;&lt;b&gt;&quot;</span>"));
        assert!(html.contains("<span class=\"tok-comment\">// é</span>"));
    }

    #[test]
    fn texts_and_bodies_must_match() {
        let meta = r#"{
            "published": "2026-01-02",
            "translations": {
                "fr": { "title": "a", "description": "b", "category": "c", "tags": ["d"] }
            }
        }"#;
        let bodies = |fr: Option<&str>| Translations {
            fr: fr.map(str::to_owned),
            en: None,
            es: None,
        };
        assert!(parse("demo", meta, bodies(Some("Texte."))).is_ok());
        assert!(parse("demo", meta, bodies(None)).is_err());
        assert!(parse("../demo", meta, bodies(Some("Texte."))).is_err());
    }
}
