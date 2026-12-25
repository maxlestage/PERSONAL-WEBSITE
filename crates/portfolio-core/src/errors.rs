//! Les erreurs du portfolio.

use std::path::PathBuf;

/// Une erreur de configuration, de contenu ou de génération.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("chemin de base invalide « {0} » (attendu : /NOM/)")]
    BasePath(String),
    #[error("adresse refusée « {url} » : {reason}")]
    Url { url: String, reason: String },
    #[error("contenu invalide dans {file} : {reason}")]
    Content { file: String, reason: String },
    #[error("chemin hors du répertoire d'export : {0}")]
    OutsideExport(String),
    #[error("page obligatoire {path} : {reason}")]
    RequiredPage { path: String, reason: String },
    #[error("validation de l'export : {} problème(s)\n{}", .0.len(), .0.join("\n"))]
    Validation(Vec<String>),
    #[error("{} : {source}", path.display())]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
}

/// Le résultat des opérations du portfolio.
pub type Result<T, E = Error> = std::result::Result<T, E>;

impl Error {
    /// Une erreur de contenu dans `file`.
    pub fn content(file: impl Into<String>, reason: impl Into<String>) -> Self {
        Error::Content {
            file: file.into(),
            reason: reason.into(),
        }
    }

    /// Une erreur d'entrée-sortie sur `path`.
    pub fn io(path: impl Into<PathBuf>, source: std::io::Error) -> Self {
        Error::Io {
            path: path.into(),
            source,
        }
    }
}
