//! L'aperçu local : génère le site puis le sert sous son chemin de base, comme
//! GitHub Pages. Il n'écoute que sur cette machine et n'est jamais publié.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::Duration;

use portfolio_build::assets::export_path;
use portfolio_build::{Options, generate, project_root};
use portfolio_core::SiteConfig;

/// La taille maximale d'une requête lue.
const MAX_REQUEST: u64 = 16 * 1024;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port: u16 = match std::env::var("PORT") {
        Ok(port) => port.parse()?,
        Err(_) => 3000,
    };
    let root = project_root();
    let options = Options {
        out: root.join("target").join("preview"),
        root,
        site: SiteConfig::default(),
        refresh_github: false,
    };
    println!("{}", generate(&options).await?.summary());
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("http://127.0.0.1:{port}{}", options.site.href("/"));
    std::thread::scope(|scope| {
        for stream in listener.incoming().flatten() {
            let options = &options;
            scope.spawn(move || {
                // Un navigateur peut fermer la connexion à tout moment.
                let _ = serve(stream, &options.out, &options.site);
            });
        }
    });
    Ok(())
}

fn serve(mut stream: TcpStream, out: &Path, site: &SiteConfig) -> std::io::Result<()> {
    stream.set_read_timeout(Some(Duration::from_secs(5)))?;
    let mut reader = BufReader::new((&stream).take(MAX_REQUEST));
    let mut request = String::new();
    reader.read_line(&mut request)?;
    // Les en-têtes sont lus pour que la fermeture ne coupe pas la réponse.
    let mut line = String::new();
    while reader.read_line(&mut line)? > 2 {
        line.clear();
    }
    let target = request.split_whitespace().nth(1).unwrap_or("/");
    let response = respond(target, out, site);
    let location = response
        .location
        .map(|url| format!("Location: {url}\r\n"))
        .unwrap_or_default();
    write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{location}Connection: close\r\n\r\n",
        response.status,
        response.kind,
        response.body.len(),
    )?;
    stream.write_all(&response.body)
}

struct Response {
    status: &'static str,
    kind: &'static str,
    body: Vec<u8>,
    location: Option<String>,
}

/// Le fichier d'une adresse, une redirection vers un dossier, ou la page 404.
fn respond(target: &str, out: &Path, site: &SiteConfig) -> Response {
    let path = target.split(['?', '#']).next().unwrap_or(target);
    let redirect = |url: String| Response {
        status: "302 Found",
        kind: "text/plain",
        body: Vec::new(),
        location: Some(url),
    };
    let base = site.href("/");
    if path == "/" && base != "/" {
        return redirect(base);
    }
    if let Some(relative) = path.strip_prefix(&base) {
        let name = if relative.is_empty() || relative.ends_with('/') {
            format!("{relative}index.html")
        } else {
            relative.to_owned()
        };
        if let Ok(file) = export_path(out, &name) {
            if file.is_dir() {
                return redirect(format!("{path}/"));
            }
            if let Ok(body) = std::fs::read(&file) {
                return Response {
                    status: "200 OK",
                    kind: content_type(&name),
                    body,
                    location: None,
                };
            }
        }
    }
    Response {
        status: "404 Not Found",
        kind: content_type("404.html"),
        body: std::fs::read(out.join("404.html")).unwrap_or_default(),
        location: None,
    }
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit_once('.').map_or("", |(_, extension)| extension) {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "wasm" => "application/wasm",
        "xml" => "application/xml",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "woff2" => "font/woff2",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_served_under_the_base_path_only() {
        let out = std::env::temp_dir().join(format!("portfolio-preview-{}", std::process::id()));
        std::fs::create_dir_all(out.join("fr")).unwrap();
        std::fs::write(out.join("fr/index.html"), "accueil").unwrap();
        std::fs::write(out.join("404.html"), "absente").unwrap();
        let get = |target: &str| respond(target, &out, &SiteConfig::default());

        let page = get("/PERSONAL-WEBSITE/fr/?x=1");
        assert_eq!((page.status, page.body), ("200 OK", b"accueil".to_vec()));
        assert_eq!(get("/").location.unwrap(), "/PERSONAL-WEBSITE/");
        assert_eq!(
            get("/PERSONAL-WEBSITE/fr").location.unwrap(),
            "/PERSONAL-WEBSITE/fr/"
        );
        for target in [
            "/fr/",
            "/PERSONAL-WEBSITE/absent",
            "/PERSONAL-WEBSITE/../Cargo.toml",
            "/PERSONAL-WEBSITE//etc/passwd",
        ] {
            let page = get(target);
            assert_eq!(page.status, "404 Not Found", "{target}");
            assert_eq!(page.body, b"absente", "{target}");
        }
        std::fs::remove_dir_all(&out).unwrap();
    }
}
