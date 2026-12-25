//! Les informations publiques des dépôts GitHub, récupérées à la génération.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Les dépôts connus, par identifiant de projet.
pub type Repositories = BTreeMap<String, Repository>;

/// Ce que GitHub déclare d'un dépôt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Repository {
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub url: String,
    #[serde(default)]
    pub language: Option<String>,
    /// La date de la dernière mise à jour, `AAAA-MM-JJ`.
    pub updated: String,
    #[serde(default)]
    pub stars: Option<u64>,
}
