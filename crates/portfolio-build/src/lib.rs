//! Le générateur statique du portfolio.
//!
//! L'application Paquets rend chaque page en mémoire, puis l'export ajoute les
//! ressources, les fichiers de référencement et le service worker, et vérifie tout.

#![forbid(unsafe_code)]

pub mod assets;
pub mod crawler;
pub mod exporter;
pub mod github;
pub mod html;
pub mod images;
pub mod report;
pub mod server;
pub mod validator;

pub use exporter::{Options, generate, project_root};
pub use report::Report;
