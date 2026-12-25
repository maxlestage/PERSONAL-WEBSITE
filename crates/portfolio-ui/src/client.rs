//! Le client WebAssembly : hydrate les îlots et filtre le catalogue.

use std::cell::RefCell;

use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{Document, Element, HtmlInputElement, HtmlSelectElement, Response};

use crate::catalog::{Entry, Filter, select};

thread_local! {
    static ENTRIES: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}

/// Le point d'entrée du navigateur.
#[wasm_bindgen(start)]
pub fn start() {
    paquets::hydrate(&crate::islands::ISLANDS);
    let Some(document) = web_sys::window().and_then(|w| w.document()) else {
        return;
    };
    let Some(list) = document.get_element_by_id("project-list") else {
        return;
    };
    // Écouté sur le document : l'hydratation peut remplacer les champs.
    let target = document.clone();
    let listener = Closure::<dyn FnMut(web_sys::Event)>::new(move |event: web_sys::Event| {
        let from_catalog = event
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .is_some_and(|e| e.id().starts_with("catalog-"));
        if from_catalog {
            apply(&target);
        }
    });
    let _ = document.add_event_listener_with_callback("input", listener.as_ref().unchecked_ref());
    listener.forget();

    let Some(url) = list.get_attribute("data-index") else {
        return;
    };
    spawn_local(async move {
        match load(&url).await {
            Ok(entries) => {
                ENTRIES.with(|e| *e.borrow_mut() = entries);
                apply(&document);
            }
            Err(error) => web_sys::console::error_1(&error),
        }
    });
}

/// Télécharge l'index JSON.
async fn load(url: &str) -> Result<Vec<Entry>, JsValue> {
    let window = web_sys::window().ok_or("window")?;
    let response: Response = JsFuture::from(window.fetch_with_str(url))
        .await?
        .dyn_into()?;
    if !response.ok() {
        return Err(JsValue::from_str("index du catalogue indisponible"));
    }
    let text = JsFuture::from(response.text()?).await?;
    let text = text.as_string().unwrap_or_default();
    serde_json::from_str(&text).map_err(|e| JsValue::from_str(&e.to_string()))
}

fn choice(document: &Document, id: &str) -> String {
    document
        .get_element_by_id(id)
        .and_then(|e| e.dyn_into::<HtmlSelectElement>().ok())
        .map(|e| e.value())
        .unwrap_or_default()
}

/// Affiche les cartes retenues, dans l'ordre, et annonce leur nombre.
fn apply(document: &Document) {
    let filter = Filter {
        query: document
            .get_element_by_id("catalog-query")
            .and_then(|e| e.dyn_into::<HtmlInputElement>().ok())
            .map(|e| e.value())
            .unwrap_or_default(),
        technology: choice(document, "catalog-technology"),
        category: choice(document, "catalog-category"),
        status: choice(document, "catalog-status"),
        by_name: choice(document, "catalog-sort") == "name",
    };
    let Some(list) = document.get_element_by_id("project-list") else {
        return;
    };
    ENTRIES.with(|entries| {
        let entries = entries.borrow();
        if entries.is_empty() {
            return;
        }
        let card = |slug: &str| document.get_element_by_id(&format!("project-{slug}"));
        for entry in entries.iter() {
            if let Some(card) = card(&entry.slug) {
                let _ = card.set_attribute("hidden", "");
            }
        }
        let shown = select(&entries, &filter);
        for slug in &shown {
            if let Some(card) = card(slug) {
                let _ = card.remove_attribute("hidden");
                let _ = list.append_child(&card);
            }
        }
        if let Some(count) = document.get_element_by_id("catalog-count") {
            let template = count.get_attribute("data-template").unwrap_or_default();
            count.set_text_content(Some(&template.replace("{}", &shown.len().to_string())));
        }
        if let Some(empty) = document.get_element_by_id("catalog-empty") {
            let _ = if shown.is_empty() {
                empty.remove_attribute("hidden")
            } else {
                empty.set_attribute("hidden", "")
            };
        }
    });
}
