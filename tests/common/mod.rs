//! Ce que partagent les tests d'intégration.

use std::path::{Path, PathBuf};

use portfolio_build::{Options, Report, generate, project_root};
use portfolio_core::SiteConfig;

/// Génère le vrai site dans un dossier propre au test.
pub async fn export(name: &str, site: SiteConfig) -> (PathBuf, Report) {
    let out = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let options = Options {
        root: project_root(),
        out: out.clone(),
        site,
        refresh_github: false,
    };
    let report = match generate(&options).await {
        Ok(report) => report,
        Err(error) => panic!("génération impossible : {error}"),
    };
    (out, report)
}
