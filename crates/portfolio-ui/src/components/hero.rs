//! `HeroSection` : l'ouverture du CV, dans la composition de l'accueil de RYVEX.

use paquets::prelude::*;
use portfolio_content::Step;
use portfolio_core::Section;

use crate::layout::Ctx;

/// Les technologies de prédilection du profil, reprises dans la bande sombre.
const FAVOURITES: [&str; 3] = ["Rust", "Node.js", "React.js"];

/// Le nom, le métier, l'accroche, les deux accès principaux et la bande du parcours.
pub fn hero_section(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let cv = &ctx.content.cv;
    let line = |text: String| {
        span()
            .class("line")
            .child(span().class("line-in").text(text))
    };
    // Le nom de famille est seul sur la seconde ligne, soulignée.
    let name = &ctx.content.profile.name;
    let title = match name.rsplit_once(' ') {
        Some((first, last)) => h1()
            .child(line(format!("{first} ")))
            .child(line(last.into())),
        None => h1().child(line(name.clone())),
    };
    let place = cv.facts.first().map(|fact| fact.text.get(ctx.locale));
    let meta = p()
        .class("eyebrow")
        .child(span().text(t.curriculum))
        .children(place.map(|place| span().text(place.to_owned())))
        .child(motion_toggle(ctx));
    let job = cv.title.get(ctx.locale).to_owned();
    let intro = div()
        .class("hero-cols")
        .child(p().class("hero-name").text(job))
        .child(p().class("lead").text(t.hero_lead));
    let arrow = || span().attr("aria-hidden", "true").text(" →");
    let read = a().class("button primary").href("#profil");
    let projects = a()
        .class("button")
        .href(ctx.section_link(Section::Projects));
    let actions = div()
        .class("actions")
        .child(read.text(t.read_cv).child(arrow()))
        .child(projects.text(t.hero_projects).child(arrow()));
    section().class("hero").child(
        div()
            .class("container")
            .child(meta)
            .child(title)
            .child(intro)
            .child(actions)
            .child(strip(ctx)),
    )
}

/// Le bouton qui arrête et relance tout ce qui tourne en boucle (`motion.js`).
fn motion_toggle(ctx: &Ctx<'_>) -> Element {
    button()
        .class("motion-toggle")
        .attr("type", "button")
        .attr("data-motion-toggle", "")
        .attr("aria-pressed", "false")
        .attr("aria-label", ctx.t().pause)
}

/// La bande sombre : le parcours, la formation et les technologies en trois colonnes.
fn strip(ctx: &Ctx<'_>) -> Element {
    let t = ctx.t();
    let cv = &ctx.content.cv;
    let steps = |steps: &[Step]| -> Vec<Element> {
        let line = |step: &Step| {
            let period = step.period.get(ctx.locale).to_owned();
            li().child(span().class("strip-period").text(period))
                .child(span().text(format!(" {}", step.organization)))
        };
        steps.iter().map(line).collect()
    };
    let favourites = FAVOURITES.map(|name| li().text(name)).to_vec();
    let columns = [
        ("parcours", t.experience, steps(&cv.experiences)),
        ("formation", t.education, steps(&cv.education)),
        (
            "technologies",
            ctx.section_name(Section::Technologies),
            favourites,
        ),
    ]
    .map(|(id, title, lines)| {
        let link = a().href(format!("#{id}")).text(title.to_owned());
        li().child(p().class("strip-head").child(link))
            .child(ul().class("strip-lines").children(lines))
    });
    ul().class("strip").children(columns)
}

/// Les technologies en grand, qui défilent en continu. Ce bandeau est décoratif :
/// l'accueil en donne aussi la liste.
pub fn marquee(ctx: &Ctx<'_>, names: &[&str]) -> Element {
    let track = |class: &'static str| {
        // Deux moitiés identiques : la boucle avance d'une moitié et ne se voit pas.
        let repeated = names.iter().cycle().take(names.len() * 4);
        div()
            .class(class)
            .children(repeated.map(|name| span().text((*name).to_owned())))
    };
    let tracks = div()
        .class("marquee-tracks")
        .attr("aria-hidden", "true")
        .child(track("marquee-track"))
        .child(track("marquee-track reverse"));
    div()
        .class("marquee")
        .child(tracks)
        .child(motion_toggle(ctx))
}
