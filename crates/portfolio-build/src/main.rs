//! `portfolio-build` : génère le site statique, ou le vérifie avec `--check`.

use std::path::PathBuf;
use std::process::ExitCode;

use portfolio_build::{Options, generate, project_root};
use portfolio_core::SiteConfig;
use portfolio_core::config::{DEFAULT_BASE_PATH, DEFAULT_ORIGIN};

const USAGE: &str = "portfolio-build [--check] [--output DOSSIER] [--base-path /NOM/] \
                     [--origin https://…] [--refresh-github]";

#[derive(Debug, PartialEq, Eq)]
struct Command {
    /// Génère dans un dossier temporaire de `target/`, seulement pour vérifier.
    check: bool,
    refresh_github: bool,
    output: PathBuf,
    base_path: String,
    origin: String,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Command, String> {
    let mut command = Command {
        check: false,
        refresh_github: false,
        output: PathBuf::from("dist"),
        base_path: DEFAULT_BASE_PATH.to_owned(),
        origin: DEFAULT_ORIGIN.to_owned(),
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .filter(|v| !v.is_empty() && !v.starts_with("--"))
                .ok_or_else(|| format!("{arg} attend une valeur\n{USAGE}"))
        };
        match arg.as_str() {
            "--check" => command.check = true,
            "--refresh-github" => command.refresh_github = true,
            "--output" => command.output = PathBuf::from(value()?),
            "--base-path" => command.base_path = value()?,
            "--origin" => command.origin = value()?,
            _ => return Err(format!("option inconnue : {arg}\n{USAGE}")),
        }
    }
    Ok(command)
}

async fn run() -> Result<String, String> {
    let command = parse(std::env::args().skip(1))?;
    let site = SiteConfig::new(&command.origin, &command.base_path).map_err(|e| e.to_string())?;
    let root = project_root();
    let out = if command.check {
        root.join("target").join("check")
    } else {
        command.output
    };
    let options = Options {
        root,
        out,
        site,
        refresh_github: command.refresh_github,
    };
    let report = generate(&options).await.map_err(|e| e.to_string())?;
    Ok(report.summary())
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(summary) => {
            println!("{summary}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Échec de la génération : {error}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn command(line: &str) -> Result<Command, String> {
        parse(line.split_whitespace().map(str::to_owned))
    }

    #[test]
    fn reads_the_options_of_the_workflows() {
        let default = command("").unwrap();
        assert_eq!(default.output, PathBuf::from("dist"));
        assert_eq!(default.base_path, "/PERSONAL-WEBSITE/");
        assert!(command("--check").unwrap().check);
        let publish = command("--base-path /x/ --output site --refresh-github").unwrap();
        assert_eq!(publish.base_path, "/x/");
        assert_eq!(publish.output, PathBuf::from("site"));
        assert!(publish.refresh_github);
    }

    #[test]
    fn refuses_incomplete_or_unknown_options() {
        for line in ["--output", "--output --check", "--chek", "dist"] {
            assert!(command(line).is_err(), "{line}");
        }
    }
}
