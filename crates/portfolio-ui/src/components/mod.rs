//! Les composants de contenu des pages.

pub mod article;
pub mod cv;
pub mod hero;
pub mod home;
pub mod message;
pub mod project;
pub mod resume;
pub mod technology;
pub mod timeline;

use paquets::prelude::*;

/// Une section titrée d'une page.
pub(crate) fn block(title: &str, content: impl Into<Node>) -> Element {
    section()
        .class("block")
        .child(h2().text(title.to_owned()))
        .child(content)
}

/// Une liste à puces de textes.
pub(crate) fn bullets(items: &[String]) -> Element {
    ul().class("bullets")
        .children(items.iter().map(|item| li().text(item.clone())))
}

/// Des paragraphes à la suite.
pub(crate) fn paragraphs(items: &[String]) -> Element {
    div()
        .class("prose")
        .children(items.iter().map(|item| p().text(item.clone())))
}

/// Une date `AAAA-MM-JJ`, lisible par les machines.
pub(crate) fn date(value: &str) -> Element {
    el("time")
        .attr("datetime", value.to_owned())
        .text(value.to_owned())
}
