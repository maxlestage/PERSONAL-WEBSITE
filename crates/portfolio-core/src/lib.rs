//! Le socle du portfolio : configuration, routes localisées et erreurs typées.

#![forbid(unsafe_code)]

pub mod config;
pub mod errors;
pub mod routes;

pub use config::{SiteConfig, check_external_url};
pub use errors::{Error, Result};
pub use routes::{Route, Section, is_valid_slug};
