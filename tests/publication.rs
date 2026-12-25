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
}

#[test]
fn safari_is_tested_on_pull_requests_and_before_publishing() {
    let path = project_root().join(".github/workflows/ci.yml");
    let workflow = std::fs::read_to_string(path).unwrap();
    assert!(workflow.contains("name: CI\n"));
    assert!(workflow.contains("  push:\n  pull_request:\n  workflow_call:\n"));
    let condition = "github.event_name == 'pull_request' || github.workflow != 'CI'";
    assert!(workflow.contains(condition));
    assert!(workflow.contains(r#"'["chrome","firefox","safari"]'"#));
}
