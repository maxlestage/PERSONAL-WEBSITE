//! La publication part de la branche du dépôt, après toutes les vérifications.

use portfolio_build::project_root;

#[test]
fn the_site_is_published_from_the_default_branch() {
    let path = project_root().join(".github/workflows/pages.yml");
    let workflow = std::fs::read_to_string(path).unwrap();
    // La branche du dépôt est `master` : sans elle, rien ne se publierait.
    assert!(workflow.contains("branches: [master, main]"));
    let guard = "if: github.ref_name == github.event.repository.default_branch";
    assert_eq!(workflow.matches(guard).count(), 2);
    assert!(workflow.contains("uses: ./.github/workflows/ci.yml"));
    assert!(workflow.contains("needs: verify"));
    // L'adresse publique est contrôlée après la publication.
    let position = |step: &str| workflow.find(&format!("- name: {step}\n")).unwrap();
    assert!(position("Deploy") < position("Check the published site"));
    // L'accueil à la racine d'abord : c'est l'adresse que l'on ouvre.
    assert!(workflow.contains("for path in \"\" fr/ en/ es/ "));
}

#[test]
fn a_missing_mac_does_not_block_the_publication() {
    let read = |name: &str| {
        let path = project_root().join(".github/workflows").join(name);
        std::fs::read_to_string(path).unwrap()
    };
    for name in ["ci.yml", "pages.yml"] {
        assert!(!read(name).contains("macos-"), "{name}");
    }
    let ci = read("ci.yml");
    assert!(ci.contains("  push:\n  pull_request:\n  workflow_call:\n"));
    assert!(ci.contains("browser: [chrome, firefox]"));
    // Safari reste testé, à part.
    let safari = read("safari.yml");
    assert!(safari.contains("branches: [master, main]"));
    assert!(safari.contains("runs-on: macos-latest"));
    assert!(safari.contains("BROWSER=safari cargo test --test browser"));
}
