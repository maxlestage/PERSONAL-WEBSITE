//! Les informations publiques des dépôts, demandées à GitHub pendant la génération.
//!
//! `data/github.json` garde les dernières données valides : une panne de GitHub ne
//! bloque pas la publication et n'efface rien.

use std::path::Path;
use std::time::Duration;

use portfolio_content::{Content, Project, is_valid_date};
use portfolio_core::{Error, Result, check_external_url};
use portfolio_ui::github::{Repositories, Repository};
use reqwest::StatusCode;
use serde::Deserialize;

const CACHE: &str = "data/github.json";
const GITHUB: &str = "https://github.com/";
const TIMEOUT: Duration = Duration::from_secs(10);

/// La réponse de l'API, limitée aux champs utiles.
#[derive(Debug, Deserialize)]
struct ApiRepository {
    name: String,
    description: Option<String>,
    html_url: String,
    language: Option<String>,
    pushed_at: Option<String>,
    stargazers_count: Option<u64>,
    #[serde(default)]
    private: bool,
}

/// Les données connues, actualisées auprès de GitHub si `refresh` est demandé.
pub async fn load(
    root: &Path,
    content: &Content,
    refresh: bool,
    warnings: &mut Vec<String>,
) -> Result<Repositories> {
    let path = root.join(CACHE);
    let mut known = if path.is_file() {
        let json = std::fs::read_to_string(&path).map_err(|e| Error::io(&path, e))?;
        parse(&json)?
    } else {
        Repositories::new()
    };
    if refresh {
        update(content, &mut known, warnings).await;
        let failed = |e: serde_json::Error| Error::content(CACHE, e.to_string());
        let json = serde_json::to_string_pretty(&known).map_err(failed)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
        }
        std::fs::write(&path, json + "\n").map_err(|e| Error::io(&path, e))?;
    }
    // Un projet retiré du catalogue ne reste pas dans les données.
    known.retain(|slug, _| content.project(slug).is_some());
    Ok(known)
}

/// Lit et valide les données conservées.
pub fn parse(json: &str) -> Result<Repositories> {
    let known: Repositories =
        serde_json::from_str(json).map_err(|e| Error::content(CACHE, e.to_string()))?;
    for repository in known.values() {
        check(repository)?;
    }
    Ok(known)
}

fn check(repository: &Repository) -> Result<()> {
    check_external_url(&repository.url)?;
    if !repository.url.starts_with(GITHUB) || !is_valid_date(&repository.updated) {
        let reason = format!("dépôt invalide : {}", repository.name);
        return Err(Error::content(CACHE, reason));
    }
    Ok(())
}

/// Une requête par projet, l'une après l'autre, jusqu'à la limite de GitHub.
async fn update(content: &Content, known: &mut Repositories, warnings: &mut Vec<String>) {
    let client = match reqwest::Client::builder()
        .user_agent("maxlestage-personal-website")
        .timeout(TIMEOUT)
        .build()
    {
        Ok(client) => client,
        Err(error) => {
            warnings.push(format!("GitHub : {error}"));
            return;
        }
    };
    let owner = content
        .profile
        .links
        .iter()
        .find_map(|link| link.url.strip_prefix(GITHUB));
    let token = std::env::var("GITHUB_TOKEN").unwrap_or_default();
    for project in &content.projects {
        let Some(name) = full_name(project, owner) else {
            continue;
        };
        let mut request = client
            .get(format!("https://api.github.com/repos/{name}"))
            .header("accept", "application/vnd.github+json");
        if !token.is_empty() {
            request = request.bearer_auth(&token);
        }
        let response = match request.send().await {
            Ok(response) => response,
            Err(error) => {
                warnings.push(format!("GitHub, {name} : {error}"));
                continue;
            }
        };
        let status = response.status();
        if matches!(
            status,
            StatusCode::FORBIDDEN | StatusCode::TOO_MANY_REQUESTS
        ) {
            warnings.push(format!("GitHub refuse d'autres requêtes ({status})"));
            return;
        }
        if !status.is_success() {
            warnings.push(format!("GitHub, {name} : {status}"));
            continue;
        }
        match response.json::<ApiRepository>().await {
            Ok(found) => match public(found) {
                Some(repository) => {
                    known.insert(project.slug.clone(), repository);
                }
                None => {
                    known.remove(&project.slug);
                    warnings.push(format!("GitHub, {name} : dépôt privé ou incomplet"));
                }
            },
            Err(error) => warnings.push(format!("GitHub, {name} : {error}")),
        }
    }
}

/// Le dépôt renseigné, sinon celui du même nom chez l'auteur : GitHub le confirme.
fn full_name(project: &Project, owner: Option<&str>) -> Option<String> {
    let name = match &project.repository {
        Some(url) => url.strip_prefix(GITHUB)?.trim_end_matches('/').to_owned(),
        None => format!("{}/{}", owner?.trim_end_matches('/'), project.name),
    };
    let valid = name.split('/').count() == 2
        && name.split('/').all(|part| {
            !part.is_empty()
                && part != ".."
                && part
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        });
    valid.then_some(name)
}

/// Les informations publiables : jamais celles d'un dépôt privé.
fn public(found: ApiRepository) -> Option<Repository> {
    if found.private {
        return None;
    }
    let repository = Repository {
        name: found.name,
        description: found.description,
        url: found.html_url,
        language: found.language,
        updated: found.pushed_at?.get(..10)?.to_owned(),
        stars: found.stargazers_count,
    };
    check(&repository).ok()?;
    Some(repository)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn api(private: bool, url: &str) -> ApiRepository {
        ApiRepository {
            name: "Demo".into(),
            description: None,
            html_url: url.into(),
            language: Some("Rust".into()),
            pushed_at: Some("2026-01-02T03:04:05Z".into()),
            stargazers_count: Some(0),
            private,
        }
    }

    #[test]
    fn only_public_repositories_are_published() {
        let url = "https://github.com/maxlestage/Demo";
        assert_eq!(public(api(false, url)).unwrap().updated, "2026-01-02");
        assert_eq!(public(api(true, url)), None);
        assert_eq!(public(api(false, "javascript:alert(1)")), None);
        assert_eq!(public(api(false, "https://example.com/x")), None);
    }

    #[test]
    fn invalid_saved_data_is_refused() {
        assert!(parse("{}").unwrap().is_empty());
        let json = r#"{"demo":{"name":"Demo","url":"https://github.com/a/b","updated":"hier"}}"#;
        assert!(parse(json).is_err());
        assert!(parse(&json.replace("hier", "2026-01-02")).is_ok());
    }
}
