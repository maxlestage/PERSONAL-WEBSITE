//! La recherche, les filtres et les tris du catalogue, communs au générateur (qui
//! écrit l'index JSON) et au navigateur (qui le lit).

use serde::{Deserialize, Serialize};

/// Un projet dans l'index JSON.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub slug: String,
    pub name: String,
    pub category: String,
    pub status: String,
    pub technologies: Vec<String>,
    pub featured: bool,
    pub order: u32,
}

/// Les critères choisis. Un critère vide accepte tous les projets.
#[derive(Clone, Debug, Default)]
pub struct Filter {
    pub query: String,
    pub technology: String,
    pub category: String,
    pub status: String,
    /// Tri alphabétique, sinon par mise en avant.
    pub by_name: bool,
}

/// Les identifiants des projets retenus, dans l'ordre d'affichage.
pub fn select<'a>(entries: &'a [Entry], filter: &Filter) -> Vec<&'a str> {
    let query = filter.query.trim().to_lowercase();
    let accepts = |wanted: &str, value: &str| wanted.is_empty() || wanted == value;
    let mut found: Vec<&Entry> = entries
        .iter()
        .filter(|e| {
            e.name.to_lowercase().contains(&query)
                && accepts(&filter.category, &e.category)
                && accepts(&filter.status, &e.status)
                && (filter.technology.is_empty() || e.technologies.contains(&filter.technology))
        })
        .collect();
    found.sort_by_key(|e| {
        let name = e.name.to_lowercase();
        if filter.by_name {
            (false, 0, name)
        } else {
            (!e.featured, e.order, name)
        }
    });
    found.into_iter().map(|e| e.slug.as_str()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries() -> Vec<Entry> {
        [
            ("ryvex", "compiler", "Rust", true, 1),
            ("paquets", "framework", "WebAssembly", true, 2),
            ("atlas", "framework", "Rust", false, 3),
        ]
        .into_iter()
        .map(|(slug, category, technology, featured, order)| Entry {
            slug: slug.into(),
            name: slug.to_uppercase(),
            category: category.into(),
            status: "development".into(),
            technologies: vec![technology.into()],
            featured,
            order,
        })
        .collect()
    }

    #[test]
    fn sorts_by_selection_or_by_name() {
        let entries = entries();
        let mut filter = Filter::default();
        assert_eq!(select(&entries, &filter), ["ryvex", "paquets", "atlas"]);
        filter.by_name = true;
        assert_eq!(select(&entries, &filter), ["atlas", "paquets", "ryvex"]);
    }

    #[test]
    fn criteria_are_combined() {
        let entries = entries();
        let filter = Filter {
            category: "framework".into(),
            technology: "Rust".into(),
            ..Filter::default()
        };
        assert_eq!(select(&entries, &filter), ["atlas"]);
        let filter = Filter {
            query: "  RyV ".into(),
            ..Filter::default()
        };
        assert_eq!(select(&entries, &filter), ["ryvex"]);
        let filter = Filter {
            status: "archived".into(),
            ..Filter::default()
        };
        assert!(select(&entries, &filter).is_empty());
    }
}
