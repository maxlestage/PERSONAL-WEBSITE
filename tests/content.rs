//! Les contenus publiés : la sélection de projets et les trois langues.

use portfolio_build::project_root;
use portfolio_content::Content;
use portfolio_i18n::Locale;

fn content() -> Content {
    Content::load(&project_root().join("content")).unwrap()
}

#[test]
fn the_selection_follows_the_specification() {
    let content = content();
    let names: Vec<&str> = content.projects.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "RYVEX",
            "PAQUETS",
            "FERRO",
            "HOSTRIX",
            "VYRON",
            "RYTHME",
            "RUNIX",
            "Brocolis",
            "KeyForge",
            "Nuage",
            "Facile",
            "RYFLOW",
            "wisq",
            "ORCHESTRA",
            "ARTEON",
            "LUMA",
            "Seriously",
            "FerroSwift",
            "Solidify",
            "ADZERO",
            "mxTorrent"
        ]
    );
    let taglines: Vec<&str> = content
        .projects
        .iter()
        .take(4)
        .map(|p| p.tagline.as_str())
        .collect();
    assert_eq!(
        taglines,
        [
            "Compiler infrastructure",
            "Rust full-stack",
            "Package manager",
            "Deployment platform"
        ]
    );
}

#[test]
fn the_descriptions_are_those_requested() {
    let content = content();
    for (slug, expected) in [
        (
            "ryvex",
            "Infrastructure de compilation native en Rust, alternative ambitieuse à LLVM.",
        ),
        (
            "paquets",
            "Framework full-stack Rust réunissant serveur, sécurité, base de données et interface.",
        ),
        (
            "ferro",
            "Gestionnaire de paquets natif et indépendant en Rust.",
        ),
        (
            "hostrix",
            "Plateforme indépendante de déploiement et d'hébergement logiciel.",
        ),
        (
            "vyron",
            "Environnement de développement logiciel nouvelle génération.",
        ),
        (
            "rythme",
            "Langage de programmation conçu pour son propre écosystème logiciel.",
        ),
    ] {
        let project = content.project(slug).unwrap();
        let text = project.translations.exact(Locale::Fr).unwrap();
        assert_eq!(text.description, expected, "{slug}");
    }
}

#[test]
fn every_content_exists_in_three_languages() {
    let content = content();
    for locale in Locale::ALL {
        let code = locale.code();
        assert!(content.profile.translations.exact(locale).is_some());
        for project in &content.projects {
            let text = project.translations.exact(locale);
            assert!(text.is_some(), "{} {code}", project.slug);
        }
        for article in &content.articles {
            let body = article.bodies.exact(locale);
            assert!(body.is_some(), "{} {code}", article.slug);
        }
        for group in &content.technologies {
            assert!(group.title.exact(locale).is_some(), "{} {code}", group.id);
        }
    }
}

#[test]
fn every_logo_and_illustration_exists() {
    let assets = project_root().join("assets");
    for project in &content().projects {
        assert!(assets.join("logos").join(&project.logo).is_file());
        // Chaque projet a ses captures, dans une langue au moins.
        assert!(project.images.len() >= 2, "{}", project.slug);
        for image in &project.images {
            for (_, file) in image.file.iter() {
                assert!(assets.join("images").join(file).is_file(), "{file}");
            }
        }
    }
}
