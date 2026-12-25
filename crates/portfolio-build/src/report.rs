//! Le rapport de génération et le poids des ressources.

use std::io::Write;
use std::path::Path;

use flate2::Compression;
use flate2::write::GzEncoder;
use portfolio_core::{Error, Result};
use serde::Serialize;

use crate::assets::files;

/// Les octets compressés (gzip) des ressources chargées par les pages.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Weights {
    pub css: usize,
    pub js: usize,
    pub wasm: usize,
    pub largest_page: usize,
}

/// Ce que la génération a produit.
#[derive(Clone, Debug, Serialize)]
pub struct Report {
    pub base_path: String,
    pub version: String,
    pub pages: Vec<String>,
    pub files: usize,
    pub weights: Weights,
    pub warnings: Vec<String>,
}

/// Mesure l'export. Le service worker n'est pas une ressource initiale.
pub fn weights(out: &Path) -> Result<Weights> {
    let mut weights = Weights::default();
    for (name, path) in files(out)? {
        let kind = name.rsplit_once('.').map_or("", |(_, extension)| extension);
        if !matches!(kind, "css" | "js" | "wasm" | "html") || name == "sw.js" {
            continue;
        }
        let bytes = std::fs::read(&path).map_err(|e| Error::io(&path, e))?;
        let size = compressed(&bytes).map_err(|e| Error::io(&path, e))?;
        match kind {
            "css" => weights.css += size,
            "js" => weights.js += size,
            "wasm" => weights.wasm += size,
            _ => weights.largest_page = weights.largest_page.max(size),
        }
    }
    Ok(weights)
}

fn compressed(bytes: &[u8]) -> std::io::Result<usize> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(bytes)?;
    Ok(encoder.finish()?.len())
}

impl Report {
    /// Le résumé affiché dans le terminal et les journaux de la CI.
    pub fn summary(&self) -> String {
        let Weights {
            css,
            js,
            wasm,
            largest_page,
        } = self.weights;
        let mut text = format!(
            "{} pages, {} fichiers, version {}, chemin de base {}\n\
             Compressés : CSS {css} o, JavaScript {js} o, WebAssembly {wasm} o, \
             plus grande page {largest_page} o",
            self.pages.len(),
            self.files,
            self.version,
            self.base_path,
        );
        for warning in &self.warnings {
            text.push_str(&format!("\nAttention : {warning}"));
        }
        text
    }
}
