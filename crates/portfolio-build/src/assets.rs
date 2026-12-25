//! Les ressources : feuille de style, copies et écriture confinée à l'export.

use std::path::{Component, Path, PathBuf};

use portfolio_core::{Error, Result};

/// Les feuilles de style, dans l'ordre de la cascade.
const STYLES: [&str; 6] = [
    "tokens.css",
    "global.css",
    "layout.css",
    "components.css",
    "animations.css",
    "responsive.css",
];

/// La feuille de style du site, réunie en un seul fichier.
pub fn stylesheet(root: &Path) -> Result<String> {
    let mut css = String::new();
    for name in STYLES {
        let path = root.join("styles").join(name);
        css.push_str(&std::fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?);
    }
    Ok(css)
}

/// Une empreinte FNV-1a, suffisante pour distinguer deux versions.
pub fn fingerprint<'a>(parts: impl IntoIterator<Item = &'a [u8]>) -> String {
    let hash = parts
        .into_iter()
        .flatten()
        .fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("{hash:016x}")
}

/// Le fichier d'un chemin du site, toujours à l'intérieur de `out`.
pub fn export_path(out: &Path, path: &str) -> Result<PathBuf> {
    let relative = Path::new(path.strip_prefix('/').unwrap_or(path));
    let inside = !path.contains(['\\', '\0'])
        && relative.components().next().is_some()
        && relative
            .components()
            .all(|c| matches!(c, Component::Normal(_)));
    if inside {
        Ok(out.join(relative))
    } else {
        Err(Error::OutsideExport(path.to_owned()))
    }
}

/// Écrit un fichier de l'export et crée ses dossiers.
pub fn write(out: &Path, path: &str, bytes: &[u8]) -> Result<()> {
    let file = export_path(out, path)?;
    if let Some(parent) = file.parent() {
        std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
    }
    std::fs::write(&file, bytes).map_err(|e| Error::io(&file, e))
}

/// Tous les fichiers d'un dossier, triés, avec leur chemin relatif. Un dossier
/// absent est vide ; un lien symbolique est refusé.
pub fn files(dir: &Path) -> Result<Vec<(String, PathBuf)>> {
    let mut found = Vec::new();
    if dir.is_dir() {
        collect(dir, "", &mut found)?;
    }
    found.sort();
    Ok(found)
}

fn collect(dir: &Path, prefix: &str, found: &mut Vec<(String, PathBuf)>) -> Result<()> {
    for entry in std::fs::read_dir(dir).map_err(|e| Error::io(dir, e))? {
        let entry = entry.map_err(|e| Error::io(dir, e))?;
        let path = entry.path();
        let kind = entry.file_type().map_err(|e| Error::io(&path, e))?;
        let name = format!("{prefix}{}", entry.file_name().to_string_lossy());
        if kind.is_symlink() {
            return Err(Error::OutsideExport(path.display().to_string()));
        }
        if kind.is_dir() {
            collect(&path, &format!("{name}/"), found)?;
        } else {
            found.push((name, path));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_cannot_leave_the_export() {
        let out = Path::new("dist");
        for path in ["", "/", "../x", "/fr/../../x", "//etc/passwd", "a\\..\\b"] {
            assert!(export_path(out, path).is_err(), "{path}");
        }
        assert_eq!(
            export_path(out, "/fr/index.html").unwrap(),
            out.join("fr/index.html")
        );
    }

    #[test]
    fn fingerprints_follow_the_content() {
        let print = |text: &str| fingerprint([text.as_bytes()]);
        assert_eq!(print("a"), print("a"));
        assert_ne!(print("a"), print("b"));
        assert_eq!(print("a").len(), 16);
    }
}
