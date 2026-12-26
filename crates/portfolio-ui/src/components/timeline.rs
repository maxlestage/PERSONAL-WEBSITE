//! `Timeline` : la chronologie des postes et des formations.

use paquets::prelude::*;
use portfolio_content::Step;
use portfolio_content::cv::Text;

use super::technology::badges;
use crate::layout::Ctx;

/// Des postes ou des formations avec leur détail, du plus récent au plus ancien.
pub fn timeline(ctx: &Ctx<'_>, steps: &[Step]) -> Element {
    let item = |step: &Step| {
        step_head(ctx, step)
            .children(step_details(ctx, step))
            .children(step_stack(step))
    };
    let items: Vec<Element> = steps.iter().map(item).collect();
    ol().class("timeline").children(items)
}

/// La même chronologie en bref, sans le détail des missions.
pub fn timeline_summary(ctx: &Ctx<'_>, steps: &[Step]) -> Element {
    let item = |step: &Step| step_head(ctx, step).children(step_stack(step));
    let items: Vec<Element> = steps.iter().map(item).collect();
    ol().class("timeline").children(items)
}

/// La période, l'intitulé et le lieu.
fn step_head(ctx: &Ctx<'_>, step: &Step) -> Element {
    let text = |text: &Text| text.get(ctx.locale).to_owned();
    let mut place = step.organization.clone();
    if let Some(location) = &step.location {
        place.push_str(" · ");
        place.push_str(location.get(ctx.locale));
    }
    li().child(p().class("period").text(text(&step.period)))
        .child(el("h3").text(text(&step.role)))
        .child(p().class("muted").text(place))
}

fn step_details(ctx: &Ctx<'_>, step: &Step) -> Option<Element> {
    let item = |text: &Text| li().text(text.get(ctx.locale).to_owned());
    let items: Vec<Element> = step.details.iter().map(item).collect();
    (!items.is_empty()).then(|| ul().class("bullets").children(items))
}

fn step_stack(step: &Step) -> Option<Element> {
    let names = step.stack.iter().map(String::as_str);
    (!step.stack.is_empty()).then(|| badges(names))
}
