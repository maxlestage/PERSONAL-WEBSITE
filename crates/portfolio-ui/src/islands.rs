//! Les parties interactives, rendues en HTML à la génération puis reprises par le
//! navigateur avec le même code.

use std::rc::Rc;

use paquets::prelude::*;
use serde::{Deserialize, Serialize};

/// Tous les îlots, sous le nom utilisé dans les pages.
pub const ISLANDS: [(&str, paquets::active::IslandFn); 2] =
    [("catalog", catalog), ("ecosystem", ecosystem)];

/// Une liste de choix : le libellé, puis les couples valeur et texte.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Choice {
    pub id: String,
    pub label: String,
    pub options: Vec<(String, String)>,
}

/// Les textes des outils du catalogue.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct CatalogProps {
    pub search: String,
    pub choices: Vec<Choice>,
}

/// Les champs de recherche, de filtre et de tri. Le client écoute leurs changements
/// et réordonne les cartes déjà présentes dans la page.
pub fn catalog(props: &str) -> Node {
    let props: CatalogProps = serde_json::from_str(props).unwrap_or_default();
    div()
        .class("tools")
        .attr("role", "search")
        .child(
            div()
                .class("field")
                .child(el("label").attr("for", "catalog-query").text(props.search))
                .child(
                    input()
                        .id("catalog-query")
                        .attr("type", "search")
                        .attr("autocomplete", "off"),
                ),
        )
        .children(props.choices.into_iter().map(|choice| {
            let id = format!("catalog-{}", choice.id);
            div()
                .class("field")
                .child(el("label").attr("for", id.clone()).text(choice.label))
                .child(
                    el("select").id(id).children(
                        choice
                            .options
                            .into_iter()
                            .map(|(value, text)| el("option").attr("value", value).text(text)),
                    ),
                )
        }))
        .into()
}

/// Un projet dans la carte de l'écosystème.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EcosystemNode {
    pub name: String,
    pub description: String,
    pub href: String,
    /// Les positions des projets liés.
    pub related: Vec<usize>,
}

/// Les données de la carte de l'écosystème.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct EcosystemProps {
    pub label: String,
    pub related_label: String,
    pub nodes: Vec<EcosystemNode>,
}

/// La carte : choisir un projet met en évidence ceux auxquels il est lié.
pub fn ecosystem(props: &str) -> Node {
    let props: EcosystemProps = serde_json::from_str(props).unwrap_or_default();
    let nodes = Rc::new(props.nodes);
    let selected = use_state(0usize);
    let buttons: Vec<Element> = nodes
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let linked_to = node.related.clone();
            button()
                .class("map-node")
                .class_if("is-related", move || linked_to.contains(&selected.get()))
                .attr("type", "button")
                .attr_dyn("aria-pressed", move || (selected.get() == i).to_string())
                .on_click(move |_| selected.set(i))
                .text(node.name.clone())
        })
        .collect();
    let related_label = props.related_label;
    div()
        .class("map")
        .child(
            div()
                .class("map-nodes")
                .attr("role", "group")
                .attr("aria-label", props.label)
                .children(buttons),
        )
        .child(
            div()
                .class("map-panel")
                .attr("aria-live", "polite")
                .children_dyn(move || {
                    let Some(node) = nodes.get(selected.get()) else {
                        return Vec::new();
                    };
                    let names: Vec<&str> = node
                        .related
                        .iter()
                        .filter_map(|&i| nodes.get(i).map(|n| n.name.as_str()))
                        .collect();
                    let mut panel: Vec<Node> = vec![
                        p().class("map-title")
                            .child(a().href(node.href.clone()).text(node.name.clone()))
                            .into(),
                        p().text(node.description.clone()).into(),
                    ];
                    if !names.is_empty() {
                        let names = names.join(" · ");
                        panel.push(p().text(format!("{related_label} : {names}")).into());
                    }
                    panel
                }),
        )
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_are_escaped() {
        let props = CatalogProps {
            search: "<script>".into(),
            choices: vec![Choice {
                id: "status".into(),
                label: "État".into(),
                options: vec![(String::new(), "Tout".into())],
            }],
        };
        let html = catalog(&serde_json::to_string(&props).unwrap()).render();
        assert!(!html.contains("<script>"), "{html}");
        assert!(html.contains("for=\"catalog-status\""), "{html}");
        assert!(html.contains("id=\"catalog-status\""), "{html}");
    }

    #[test]
    fn the_first_project_is_selected() {
        let node = |name: &str, related| EcosystemNode {
            name: name.into(),
            description: "d".into(),
            href: "/x/".into(),
            related,
        };
        let props = EcosystemProps {
            label: "Carte".into(),
            related_label: "Liens".into(),
            nodes: vec![node("A", vec![1]), node("B", vec![0])],
        };
        let html = ecosystem(&serde_json::to_string(&props).unwrap()).render();
        assert_eq!(html.matches("aria-pressed=\"true\"").count(), 1, "{html}");
        assert_eq!(html.matches("is-related").count(), 1, "{html}");
        assert!(html.contains("Liens : B"), "{html}");
    }
}
