//! L'export : pages, ressources, référencement, service worker, puis validation.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use portfolio_content::Content;
use portfolio_core::{Error, Result, Route, Section, SiteConfig};
use portfolio_i18n::Locale;
use portfolio_seo::{feed, robots, sitemap};
use portfolio_ui::cards::catalog_entries;
use portfolio_ui::sections::CATALOG_INDEX;
use serde::Serialize;

use crate::assets::{files, fingerprint, stylesheet, write};
use crate::crawler::{crawl, required_routes};
use crate::report::Report;
use crate::server::Site;
use crate::{github, images, validator};

/// Le dossier où les workflows déposent le bundle WebAssembly.
pub const BUNDLE: &str = "target/wasm-pkg";

/// Le fichier qui distingue un export d'un autre dossier. Il désactive aussi Jekyll.
const MARKER: &str = ".nojekyll";

/// Les réglages d'une génération.
#[derive(Clone, Debug)]
pub struct Options {
    /// La racine du dépôt.
    pub root: PathBuf,
    pub out: PathBuf,
    pub site: SiteConfig,
    /// Actualiser les données publiques auprès de GitHub.
    pub refresh_github: bool,
}

/// La racine du dépôt dont ce générateur est issu.
pub fn project_root() -> PathBuf {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    here.ancestors().nth(2).unwrap_or(here).to_owned()
}

/// Un fichier : son chemin relatif et ses octets.
type File = (String, Vec<u8>);

/// Ce qui est lu avant de rendre la première page.
struct Sources {
    site: Arc<Site>,
    css: String,
    catalog: String,
    public: Vec<File>,
    bundle: Vec<File>,
    warnings: Vec<String>,
}

async fn load(options: &Options) -> Result<Sources> {
    let root = &options.root;
    let mut warnings = Vec::new();
    let content = Content::load(&root.join("content"))?;
    let repositories = github::load(root, &content, options.refresh_github, &mut warnings).await?;
    let css = stylesheet(root)?;
    let catalog = json("projects.json", &catalog_entries(&content))?;
    let public = read_all(&root.join("public"))?;
    let mut bundle = read_all(&root.join(BUNDLE))?;
    bundle.retain(|(name, _)| name.ends_with(".js") || name.ends_with(".wasm"));
    if bundle.is_empty() {
        warnings.push(format!(
            "{BUNDLE} ne contient pas de bundle : les îlots resteront statiques"
        ));
    }
    let mut parts = vec![css.as_bytes(), catalog.as_bytes()];
    parts.extend(
        public
            .iter()
            .chain(&bundle)
            .map(|(_, bytes)| bytes.as_slice()),
    );
    let version = fingerprint(parts);
    Ok(Sources {
        site: Arc::new(Site {
            config: options.site.clone(),
            content,
            repositories,
            version,
        }),
        css,
        catalog,
        public,
        bundle,
        warnings,
    })
}

/// Génère tout le site dans `options.out`, le valide et rend son rapport.
pub async fn generate(options: &Options) -> Result<Report> {
    let sources = load(options).await?;
    let site = &sources.site;
    let config = &site.config;
    let out = options.out.as_path();
    // Les pages d'abord : une erreur de rendu laisse l'ancien export intact.
    let pages = crawl(site.clone(), &required_routes(&site.content)).await?;

    clean(out)?;
    write(out, MARKER, b"")?;
    for page in &pages {
        write(
            out,
            &format!("{}index.html", page.path),
            page.html.as_bytes(),
        )?;
    }
    write(out, "/site.css", sources.css.as_bytes())?;
    write(out, CATALOG_INDEX, sources.catalog.as_bytes())?;
    for (name, bytes) in read_all(&options.root.join("assets"))? {
        write(out, &format!("/assets/{name}"), &bytes)?;
    }
    for (name, bytes) in &sources.bundle {
        write(out, &format!("/pkg/{name}"), bytes)?;
    }
    write_images(out)?;
    write_seo(out, site)?;

    let mut worker = None;
    for (name, bytes) in &sources.public {
        match name.as_str() {
            // Produit par `write_seo`, avec la bonne adresse.
            "robots.txt" => {}
            "sw.js" => worker = Some(text(name, bytes)?),
            "manifest.webmanifest" => {
                let manifest = fill(text(name, bytes)?, site);
                write(out, "/site.webmanifest", manifest.as_bytes())?;
            }
            _ if name.ends_with(".html") => {
                write(out, name, fill(text(name, bytes)?, site).as_bytes())?;
            }
            _ => write(out, name, bytes)?,
        }
    }
    let worker = worker.ok_or_else(|| Error::content("public/sw.js", "fichier absent"))?;
    let worker = service_worker(out, worker, &sources)?;
    write(out, "/sw.js", worker.as_bytes())?;

    let weights = validator::validate(out, config)?;
    let report = Report {
        base_path: config.href("/"),
        version: site.version.clone(),
        pages: pages.into_iter().map(|page| page.path).collect(),
        files: files(out)?.len(),
        weights,
        warnings: sources.warnings,
    };
    // À côté de l'export, pour ne pas être publié : `dist.report.json`.
    let path = out.with_extension("report.json");
    std::fs::write(&path, json("rapport", &report)?).map_err(|e| Error::io(&path, e))?;
    Ok(report)
}

/// Efface l'export précédent, et seulement un export.
fn clean(out: &Path) -> Result<()> {
    if !out.exists() {
        return Ok(());
    }
    let mut entries = std::fs::read_dir(out).map_err(|e| Error::io(out, e))?;
    if entries.next().is_some() && !out.join(MARKER).is_file() {
        return Err(Error::content(
            out.display().to_string(),
            "ce dossier n'est pas un export, il ne sera pas effacé",
        ));
    }
    std::fs::remove_dir_all(out).map_err(|e| Error::io(out, e))
}

fn write_images(out: &Path) -> Result<()> {
    for (name, size) in [
        ("icon-192", 192),
        ("icon-512", 512),
        ("apple-touch-icon", 180),
    ] {
        write(
            out,
            &format!("/assets/icons/{name}.png"),
            &images::icon(size)?,
        )?;
    }
    write(
        out,
        portfolio_seo::metadata::SHARE_IMAGE,
        &images::share_image()?,
    )
}

fn write_seo(out: &Path, site: &Site) -> Result<()> {
    let (config, content) = (&site.config, &site.content);
    write(out, "/robots.txt", robots::robots(config).as_bytes())?;
    write(out, "/sitemap.xml", sitemap::index(config).as_bytes())?;
    for locale in Locale::ALL {
        let map = sitemap::localized(config, content, locale);
        write(out, &sitemap::path(locale), map.as_bytes())?;
        let rss = feed::rss(config, content, locale);
        write(out, &feed::path(locale), rss.as_bytes())?;
    }
    Ok(())
}

/// Le service worker, avec les adresses à garder et l'empreinte de tout l'export :
/// le moindre changement publié crée un nouveau cache.
fn service_worker(out: &Path, source: &str, sources: &Sources) -> Result<String> {
    let site = &sources.site;
    let href = |path: &str| site.config.href(path);
    let versioned = |path: &str| format!("{}?v={}", href(path), site.version);

    let mut precache = vec![
        href("/"),
        versioned("/site.css"),
        versioned("/site.js"),
        versioned("/motion.js"),
        versioned(CATALOG_INDEX),
        href("/favicon.svg"),
        href("/site.webmanifest"),
    ];
    precache.extend(
        sources
            .bundle
            .iter()
            .map(|(name, _)| versioned(&format!("/pkg/{name}"))),
    );
    precache.extend(
        site.content
            .projects
            .iter()
            .map(|p| href(&format!("/assets/logos/{}", p.logo))),
    );
    for locale in Locale::ALL {
        for route in [
            Route::Section(Section::Home),
            Route::Section(Section::Projects),
            Route::Offline,
        ] {
            precache.push(href(&route.path(locale)));
        }
    }
    // Deux projets peuvent partager un logo : une adresse en double ferait échouer
    // l'installation.
    precache.sort();
    precache.dedup();

    let offline: BTreeMap<&str, String> = Locale::ALL
        .into_iter()
        .map(|locale| (locale.code(), href(&Route::Offline.path(locale))))
        .collect();
    let exported = read_all(out)?;
    let config = serde_json::json!({
        "version": fingerprint(exported.iter().map(|(_, bytes)| bytes.as_slice())),
        "base": href("/"),
        "precache": precache,
        "offline": offline,
    });
    Ok(source.replace("\"{{config}}\"", &config.to_string()))
}

/// Remplace les repères d'un fichier public par les valeurs de cette génération.
fn fill(source: &str, site: &Site) -> String {
    source
        .replace("{{base}}", &site.config.href("/"))
        .replace("{{origin}}", &site.config.absolute("/"))
        .replace("{{version}}", &site.version)
}

fn text<'a>(name: &str, bytes: &'a [u8]) -> Result<&'a str> {
    std::str::from_utf8(bytes).map_err(|e| Error::content(name, e.to_string()))
}

fn json<T: Serialize>(name: &str, value: &T) -> Result<String> {
    serde_json::to_string(value).map_err(|e| Error::content(name, e.to_string()))
}

/// Tous les fichiers d'un dossier, sans les fichiers cachés.
fn read_all(dir: &Path) -> Result<Vec<File>> {
    files(dir)?
        .into_iter()
        .filter(|(name, _)| !name.split('/').any(|part| part.starts_with('.')))
        .map(|(name, path)| {
            let bytes = std::fs::read(&path).map_err(|e| Error::io(&path, e))?;
            Ok((name, bytes))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_export_can_be_erased() {
        let dir = std::env::temp_dir().join(format!("portfolio-clean-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("important.txt"), "x").unwrap();
        assert!(clean(&dir).is_err());
        assert!(dir.join("important.txt").is_file());
        std::fs::write(dir.join(MARKER), "").unwrap();
        clean(&dir).unwrap();
        assert!(!dir.exists());
    }

    #[test]
    fn the_project_root_has_the_contents() {
        assert!(project_root().join("content").is_dir());
    }
}
