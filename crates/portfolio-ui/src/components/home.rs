//! L'accueil : le CV complet, rédigé, dans la composition du site de RYVEX.

use paquets::prelude::*;
use portfolio_core::Section;
use portfolio_i18n::Locale;

use super::bullets;
use super::hero::marquee;
use super::resume::{articles, entries, projects, records, skills};
use crate::footer::social_links;
use crate::layout::Ctx;

/// Les mots du bandeau : des technologies de la page du même nom.
const MARQUEE: [&str; 12] = [
    "Rust",
    "Node.js",
    "React.js",
    "RYTHME",
    "Paquets",
    "WebAssembly",
    "Linux",
    "Swift",
    "Kotlin",
    "Vue.js",
    "SSA",
    "PostgreSQL",
];

/// Une partie du CV : son ancre, son nom court, sa phrase d'ouverture et son texte.
struct Part {
    id: &'static str,
    name: String,
    headline: &'static str,
    lead: Option<String>,
    content: Element,
}

/// Les chiffres, le bandeau, le sommaire, puis chaque partie du CV.
pub fn home_content(ctx: &Ctx<'_>) -> Element {
    let parts = parts(ctx);
    let summary = parts.iter().enumerate().map(|(i, part)| {
        let link = a()
            .href(format!("#{}", part.id))
            .child(mark(i))
            .child(span().text(part.name.clone()));
        li().child(link)
    });
    let title = ctx.t().on_this_page;
    let summary = nav()
        .class("home-summary")
        .attr("aria-label", title)
        .child(p().class("eyebrow").text(title))
        .child(ul().children(summary));
    let parts = parts.into_iter().enumerate();
    div()
        .class("home")
        .child(div().class("container").child(figures(ctx)))
        .child(marquee(ctx, &MARQUEE))
        .child(
            div()
                .class("container")
                .child(summary)
                .children(parts.map(|(i, part)| opened(i, part))),
        )
}

/// Le repère d'une partie. Il est décoratif : le nom de la partie le suit toujours.
fn mark(index: usize) -> Element {
    span()
        .class("mark")
        .attr("aria-hidden", "true")
        .text(format!("§{:02}", index + 1))
}

/// Une partie ouverte par son repère, son nom et sa phrase en grand.
fn opened(index: usize, part: Part) -> Element {
    let name = p()
        .class("eyebrow")
        .child(mark(index))
        .child(span().text(part.name));
    let intro = div()
        .class("intro")
        .child(name)
        .child(h2().text(part.headline))
        .children(part.lead.map(|lead| p().class("lead").text(lead)));
    section()
        .class("block")
        .id(part.id)
        .child(intro)
        .child(part.content)
}

/// Toutes les parties, dans l'ordre d'un CV : le sommaire ne peut pas en oublier.
fn parts(ctx: &Ctx<'_>) -> Vec<Part> {
    let t = ctx.t();
    let h = &t.headlines;
    let cv = &ctx.content.cv;
    let part = |id, name: &str, headline, content| Part {
        id,
        name: name.to_owned(),
        headline,
        lead: None,
        content,
    };
    let section = |id, section, headline, content| Part {
        lead: Some(ctx.section_lead(section).to_owned()),
        ..part(id, ctx.section_name(section), headline, content)
    };
    let experience = with_more(
        entries(ctx, &cv.experiences),
        more(ctx, Section::Career, t.full_career),
    );
    let before = Part {
        lead: Some(cv.before_software.get(ctx.locale).to_owned()),
        ..part(
            "avant",
            t.other_experience,
            h.before,
            records(ctx, &cv.other_experiences),
        )
    };
    let skills = with_more(
        skills(ctx),
        more(ctx, Section::Technologies, t.all_technologies),
    );
    let projects = with_more(projects(ctx), more(ctx, Section::Projects, t.all_projects));
    let journal = with_more(articles(ctx), more(ctx, Section::Journal, t.all_articles));
    let languages = format!("{} · {}", t.spoken_languages, t.interests);
    vec![
        part("profil", t.profile, h.profile, profile(ctx)),
        part("parcours", t.experience, h.experience, experience),
        before,
        part(
            "formation",
            t.education,
            h.education,
            entries(ctx, &cv.education),
        ),
        section("technologies", Section::Technologies, h.skills, skills),
        section("projets", Section::Projects, h.projects, projects),
        part("approche", t.approach, h.approach, approach(ctx)),
        part("atouts", t.strengths, h.strengths, strengths(ctx)),
        part("langues", &languages, h.languages, tongues(ctx)),
        section("journal", Section::Journal, h.journal, journal),
        section("contact", Section::Contact, h.contact, contact(ctx)),
    ]
}

/// Quelques nombres, tous comptés dans les contenus publiés.
fn figures(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let content = ctx.content;
    let technologies = content.technologies.iter().map(|g| g.items.len()).sum();
    let linked = |count: usize, section: Section, label: &str| {
        let link = a().href(ctx.section_link(section)).text(label.to_owned());
        (count, el("dt").child(link))
    };
    let languages = el("dt")
        .text(t.site_languages)
        .child(span().class("muted").text(t.site_languages_list));
    let rows = [
        linked(
            content.projects.len(),
            Section::Projects,
            ctx.section_name(Section::Projects),
        ),
        linked(content.cv.experiences.len(), Section::Career, t.positions),
        linked(
            technologies,
            Section::Technologies,
            ctx.section_name(Section::Technologies),
        ),
        (Locale::ALL.len(), languages),
    ]
    .map(|(count, term)| div().child(term).child(el("dd").text(count.to_string())));
    el("dl")
        .class("figures")
        .attr("aria-label", t.at_a_glance)
        .children(rows)
}

/// Une partie de l'accueil suivie de son bouton.
fn with_more(content: Element, link: Element) -> Element {
    div().child(content).child(link)
}

/// Le bouton qui mène à la page complète.
fn more(ctx: &Ctx<'_>, section: Section, label: &'static str) -> Element {
    let link = a().class("button").href(ctx.section_link(section));
    let arrow = span().attr("aria-hidden", "true").text(" →");
    p().class("more").child(link.text(label).child(arrow))
}

/// Une phrase mise en exergue.
fn quote(text: &str) -> Element {
    el("blockquote")
        .class("quote")
        .child(p().text(text.to_owned()))
}

/// Le profil en toutes lettres, à côté de la devise.
fn profile(ctx: &Ctx<'_>) -> Element {
    let cv = &ctx.content.cv;
    let mut texts = vec![
        cv.summary.get(ctx.locale).to_owned(),
        cv.background.get(ctx.locale).to_owned(),
        cv.rust.get(ctx.locale).to_owned(),
    ];
    // La première phrase du profil est déjà l'accroche de la page.
    if let Some(text) = ctx.content.profile.translations.exact(ctx.locale) {
        texts.extend(text.intro.iter().skip(1).cloned());
    }
    let motto = quote("Building the future, one system at a time.").attr("lang", "en");
    let content = div()
        .class("editorial")
        .child(story(&texts, "story dropcap"))
        .child(motto);
    with_more(content, more(ctx, Section::About, ctx.t().more_about))
}

/// Des paragraphes de grande taille.
fn story(texts: &[String], class: &'static str) -> Element {
    let paragraphs = texts.iter().map(|text| p().text(text.clone()));
    div().class(class).children(paragraphs)
}

/// La façon de travailler et ce qu'elle vise, reprises du profil.
fn approach(ctx: &Ctx<'_>) -> Element {
    let Some((shown, text)) = ctx.content.profile.translations.best(ctx.locale) else {
        return div();
    };
    let texts = div()
        .child(story(&text.approach, "story"))
        .child(bullets(&text.goals));
    div()
        .class("editorial")
        .attr("lang", shown.code())
        .child(texts)
        .children(text.philosophy.iter().map(|text| quote(text)))
}

/// Chaque atout et ce qu'il veut dire au travail.
fn strengths(ctx: &Ctx<'_>) -> Element {
    let items = ctx.content.cv.strengths.iter().map(|strength| {
        li().class("card")
            .child(el("h3").text(strength.name.get(ctx.locale).to_owned()))
            .child(p().text(strength.text.get(ctx.locale).to_owned()))
    });
    ul().class("grid").children(items)
}

/// Les langues parlées et les centres d'intérêt.
fn tongues(ctx: &Ctx<'_>) -> Element {
    let cv = &ctx.content.cv;
    let row = |name: &str, text: String| {
        let term = el("dt").text(name.to_owned());
        div().child(term).child(el("dd").text(text))
    };
    let languages = cv.languages.iter().map(|language| {
        let text = language.text.get(ctx.locale).to_owned();
        row(language.name.get(ctx.locale), text)
    });
    let interests: Vec<&str> = cv.interests.iter().map(|i| i.get(ctx.locale)).collect();
    let rows = languages.chain([row(ctx.t().interests, interests.join(", "))]);
    el("dl").class("facts").children(rows)
}

/// Les moyens publics de contact, sans quitter l'accueil.
fn contact(ctx: &Ctx<'_>) -> Element {
    let link = more(ctx, Section::Contact, ctx.t().write_to_me);
    with_more(social_links(ctx), link)
}
