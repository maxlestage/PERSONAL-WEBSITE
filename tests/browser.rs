//! Les scénarios du cahier des charges dans un vrai navigateur, par WebDriver.
//!
//! `BROWSER` vaut `firefox` (par défaut), `chrome` ou `safari`, et `WEBDRIVER_URL`
//! donne l'adresse du pilote. `geckodriver` demande
//! `--allow-system-access`. Le bundle WebAssembly doit être construit avant :
//! `cargo test --test browser -- --ignored`.

use std::net::{TcpListener, TcpStream};
use std::process::{Child, Command};
use std::thread::sleep;
use std::time::Duration;

use portfolio_build::crawler::required_routes;
use portfolio_build::project_root;
use portfolio_content::Content;
use portfolio_i18n::Locale;
use reqwest::Client;
use serde_json::{Value, json};

const ELEMENT: &str = "element-6066-11e4-a52e-4f735466cecf";
const ESCAPE: &str = "\u{e00c}";
const TAB: &str = "\u{e004}";
const STEP: Duration = Duration::from_millis(100);

/// L'aperçu local, arrêté à la fin du test ou pour simuler une coupure.
struct Preview {
    process: Child,
    url: String,
}

impl Preview {
    fn start() -> Preview {
        let free = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = free.local_addr().unwrap().port();
        drop(free);
        let process = Command::new(env!("CARGO_BIN_EXE_personal-website"))
            .env("PORT", port.to_string())
            .spawn()
            .unwrap();
        let mut preview = Preview {
            process,
            url: format!("http://127.0.0.1:{port}/PERSONAL-WEBSITE"),
        };
        for _ in 0..1200 {
            if TcpStream::connect(("127.0.0.1", port)).is_ok() {
                return preview;
            }
            let ended = preview.process.try_wait().unwrap();
            assert!(ended.is_none(), "l'aperçu s'est arrêté");
            sleep(STEP);
        }
        panic!("l'aperçu ne répond pas");
    }

    fn stop(&mut self) {
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

impl Drop for Preview {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Une session WebDriver.
struct Browser {
    client: Client,
    session: String,
}

impl Browser {
    async fn open(capabilities: Value) -> Browser {
        let driver =
            std::env::var("WEBDRIVER_URL").unwrap_or_else(|_| "http://127.0.0.1:4444".to_owned());
        let mut browser = Browser {
            client: Client::new(),
            session: format!("{driver}/session"),
        };
        let body = json!({ "capabilities": { "alwaysMatch": capabilities } });
        let reply = browser.post("", body).await;
        let id = reply["sessionId"].as_str().unwrap();
        browser.session = format!("{driver}/session/{id}");
        browser
    }

    async fn post(&self, command: &str, body: Value) -> Value {
        let url = format!("{}{command}", self.session);
        let response = self.client.post(&url).json(&body).send().await.unwrap();
        let status = response.status();
        let mut reply: Value = response.json().await.unwrap();
        assert!(status.is_success(), "{command} {body} : {reply}");
        reply["value"].take()
    }

    async fn close(self) {
        self.client.delete(&self.session).send().await.unwrap();
    }

    async fn visit(&self, url: &str) {
        self.post("/url", json!({ "url": url })).await;
    }

    async fn run(&self, script: &str) -> Value {
        let body = json!({ "script": script, "args": [] });
        self.post("/execute/sync", body).await
    }

    /// Exécute un script qui appelle `done` avec son résultat.
    async fn run_async(&self, script: &str) -> Value {
        let script = format!("const done = arguments[arguments.length - 1]; {script}");
        let body = json!({ "script": script, "args": [] });
        self.post("/execute/async", body).await
    }

    /// Attend qu'une expression soit vraie.
    async fn wait(&self, expression: &str) {
        let script = format!("return Boolean({expression});");
        for _ in 0..100 {
            if self.run(&script).await == json!(true) {
                return;
            }
            sleep(STEP);
        }
        panic!("jamais vrai : {expression}");
    }

    async fn click(&self, selector: &str) {
        let body = json!({ "using": "css selector", "value": selector });
        let found = self.post("/element", body).await;
        let id = found[ELEMENT].as_str().unwrap();
        // ChromeDriver n'attend pas la fin du défilement doux du site : sans ceci, il
        // clique alors que l'élément est encore hors de l'écran.
        let body = json!({
            "script": "arguments[0].scrollIntoView({ behavior: 'instant', block: 'center' });",
            "args": [found],
        });
        self.post("/execute/sync", body).await;
        self.post(&format!("/element/{id}/click"), json!({})).await;
    }

    async fn press(&self, key: &str) {
        let actions = json!([
            { "type": "keyDown", "value": key },
            { "type": "keyUp", "value": key },
        ]);
        let body = json!({ "actions": [{ "type": "key", "id": "keys", "actions": actions }] });
        self.post("/actions", body).await;
    }

    async fn no_overflow(&self, page: &str) {
        let sizes = self
            .run("const e = document.documentElement; return [e.scrollWidth, e.clientWidth];")
            .await;
        let (content, screen) = (sizes[0].as_f64().unwrap(), sizes[1].as_f64().unwrap());
        assert!(content <= screen, "{page} : {content} px sur {screen} px");
    }
}

/// Change un champ du catalogue comme le ferait le visiteur.
async fn filter(browser: &Browser, field: &str, value: &str) {
    let script = format!(
        "const field = document.getElementById('catalog-{field}'); field.value = '{value}'; \
         field.dispatchEvent(new Event('input', {{ bubbles: true }}));"
    );
    browser.run(&script).await;
}

/// Attend que le catalogue montre exactement ces projets, dans cet ordre.
async fn shown(browser: &Browser, expected: &str) {
    let list = "[...document.querySelectorAll('#project-list > :not([hidden])')]\
                .map((card) => card.id.replace('project-', '')).join(' ')";
    browser.wait(&format!("{list} === '{expected}'")).await;
}

/// Attend le fond d'un thème : le papier de RYVEX, ou le graphite.
async fn background(browser: &Browser, rgb: &str) {
    let color = "getComputedStyle(document.body).backgroundColor";
    browser.wait(&format!("{color} === 'rgb({rgb})'")).await;
}

async fn navigation(browser: &Browser, url: &str) {
    browser.visit(&format!("{url}/fr/")).await;
    background(browser, "245, 243, 238").await;
    browser.click("a.button[href$='/fr/projets/']").await;
    browser
        .wait("location.pathname.endsWith('/fr/projets/')")
        .await;
    browser.click(".languages a[hreflang='en']").await;
    browser
        .wait("location.pathname.endsWith('/en/projects/')")
        .await;
    browser.wait("document.documentElement.lang === 'en'").await;

    browser.click("[data-theme-toggle]").await;
    background(browser, "9, 10, 16").await;
    browser
        .visit(&format!("{url}/fr/journal/comprendre-ssa/"))
        .await;
    background(browser, "9, 10, 16").await;
    browser
        .wait("document.querySelector('main pre code .tok-keyword')")
        .await;
    browser
        .wait("document.querySelector('main img').naturalWidth > 0")
        .await;
    browser.click("[data-theme-toggle]").await;
    background(browser, "245, 243, 238").await;

    for width in [800, 1280] {
        let size = json!({ "width": width, "height": 900 });
        browser.post("/window/rect", size).await;
        for page in ["/fr/", "/es/proyectos/", "/en/projects/ryvex/"] {
            browser.visit(&format!("{url}{page}")).await;
            browser.no_overflow(page).await;
        }
    }
}

/// Le bandeau avance et s'arrête, les nombres comptent, et chaque partie arrive.
async fn motion(browser: &Browser, url: &str) {
    browser.visit(&format!("{url}/fr/")).await;
    let accepted = "matchMedia('(prefers-reduced-motion: no-preference)').matches";
    if browser.run(&format!("return {accepted};")).await != json!(true) {
        println!("mouvement refusé par ce navigateur : rien à vérifier");
        return;
    }
    // L'ouverture couvre la page, puis s'en va ; recharger la rejoue.
    browser.post("/refresh", json!({})).await;
    let opening = "return document.documentElement.matches('.opening[data-boot]');";
    assert_eq!(browser.run(opening).await, json!(true), "pas d'ouverture");
    browser.wait("!document.querySelector('.boot')").await;

    let place = "return new DOMMatrix(getComputedStyle(\
                 document.querySelector('.marquee-track')).transform).e;";
    let before = browser.run(place).await;
    sleep(STEP * 3);
    assert_ne!(browser.run(place).await, before, "le bandeau est fixe");
    browser.click(".marquee [data-motion-toggle]").await;
    browser
        .wait("document.querySelector('.marquee [data-motion-toggle][aria-pressed=\"true\"]')")
        .await;
    sleep(STEP);
    let stopped = browser.run(place).await;
    sleep(STEP * 3);
    assert_eq!(browser.run(place).await, stopped, "le bandeau continue");
    browser
        .wait("document.querySelector('.figures dd').textContent === '21'")
        .await;

    for page in [
        "/fr/",
        "/fr/projets/",
        "/fr/projets/ryflow/",
        "/fr/parcours/",
    ] {
        browser.visit(&format!("{url}{page}")).await;
        everything_arrives(browser).await;
    }
}

/// D'un écran à l'autre jusqu'en bas : rien ne reste décalé, réduit ni caché. La vague du
/// nom, elle, ne s'arrête pas.
async fn everything_arrives(browser: &Browser) {
    browser
        .run_async(
            "const down = () => { \
             const y = scrollY; scrollBy({ top: innerHeight / 2, behavior: 'instant' }); \
             if (scrollY === y) done(true); else setTimeout(down, 60); }; down();",
        )
        .await;
    browser
        .wait(
            "document.querySelectorAll('.seen').length > 5 \
             && [...document.querySelectorAll('main *, footer *')].every((e) => { \
             if (!e.checkVisibility() || e.closest('.hero, .marquee, .button')) return true; \
             const { transform, scale, clipPath } = getComputedStyle(e); \
             return (transform === 'none' || new DOMMatrix(transform).isIdentity) \
             && (scale === 'none' || scale === '1') && !/(99|100)%/.test(clipPath) \
             && (e.tagName !== 'IMG' || e.naturalWidth > 0); })",
        )
        .await;
}

async fn islands(browser: &Browser, url: &str) {
    const ALL: &str = "ryvex paquets ferro hostrix vyron rythme runix brocolis keyforge nuage \
                       facile ryflow wisq orchestra arteon luma seriously ferroswift solidify adzero \
                       mxtorrent";
    browser.visit(&format!("{url}/fr/projets/")).await;
    // Le compteur n'est réécrit qu'une fois l'index JSON chargé : le tri le révèle.
    for _ in 0..50 {
        filter(browser, "sort", "name").await;
        let first = browser
            .run("return document.querySelector('#project-list > *').id;")
            .await;
        if first == "project-adzero" {
            break;
        }
        sleep(STEP);
    }
    shown(
        browser,
        "adzero arteon brocolis facile ferro ferroswift hostrix keyforge luma mxtorrent nuage \
         orchestra paquets runix ryflow rythme ryvex seriously solidify vyron wisq",
    )
    .await;
    filter(browser, "sort", "featured").await;
    shown(browser, ALL).await;
    filter(browser, "query", "ry").await;
    shown(browser, "ryvex rythme ryflow").await;
    filter(browser, "category", "language").await;
    shown(browser, "rythme").await;
    filter(browser, "query", "").await;
    filter(browser, "category", "").await;
    filter(browser, "category", "framework").await;
    filter(browser, "status", "active").await;
    shown(browser, "paquets facile").await;
    filter(browser, "category", "").await;
    filter(browser, "status", "archived").await;
    browser
        .wait("!document.getElementById('catalog-empty').hidden")
        .await;
    filter(browser, "status", "").await;
    filter(browser, "technology", "WebAssembly").await;
    shown(browser, "paquets nuage facile arteon solidify mxtorrent").await;

    browser.visit(&format!("{url}/fr/ecosysteme/")).await;
    browser
        .wait(
            "(() => { const node = document.querySelectorAll('.map-node')[1]; node.click(); \
             return node.getAttribute('aria-pressed') === 'true' \
             && document.querySelector('.map-panel').textContent.includes('PAQUETS'); })()",
        )
        .await;
}

async fn offline(browser: &Browser, preview: &mut Preview) {
    let url = preview.url.clone();
    browser.visit(&format!("{url}/fr/hors-ligne/")).await;
    let title = browser
        .run("return document.querySelector('h1').textContent;")
        .await;
    browser.wait("navigator.serviceWorker.controller").await;
    let caches = browser
        .run_async("caches.keys().then((names) => done(names.join(' ')));")
        .await;
    let caches = caches.as_str().unwrap();
    assert!(caches.contains("personal-website-"), "{caches}");
    assert!(!caches.contains("personal-website-old"), "{caches}");

    preview.stop();
    browser.visit(&format!("{url}/en/")).await;
    browser.wait("document.documentElement.lang === 'en'").await;
    browser.wait("document.querySelector('.grid')").await;
    // Jamais visitée : la page hors connexion la remplace.
    browser
        .visit(&format!("{url}/fr/informations-legales/"))
        .await;
    browser
        .wait(&format!(
            "document.querySelector('h1').textContent === {title}"
        ))
        .await;
}

/// Le menu et la largeur d'un petit téléphone. Une fenêtre de Firefox ne descend pas
/// sous 500 pixels : c'est son zoom, gardé d'une page à l'autre, qui la ramène à 320.
async fn phone(url: &str) {
    let browser = Browser::open(json!({
        "browserName": "firefox",
        "moz:firefoxOptions": { "args": ["-headless"] }
    }))
    .await;
    browser.visit(&format!("{url}/fr/")).await;
    let size = json!({ "width": 549, "height": 1098 });
    browser.post("/window/rect", size).await;
    let context = |name: &str| json!({ "context": name });
    browser.post("/moz/context", context("chrome")).await;
    browser.run("return void FullZoom.setZoom(1.7);").await;
    browser.post("/moz/context", context("content")).await;
    browser.wait("innerWidth === 320").await;
    let content = Content::load(&project_root().join("content")).unwrap();
    for route in required_routes(&content) {
        for locale in Locale::ALL {
            let path = route.path(locale);
            browser.visit(&format!("{url}{path}")).await;
            browser.no_overflow(&path).await;
        }
    }
    browser.visit(&format!("{url}/fr/")).await;
    browser.wait("innerWidth === 320").await;
    browser.click(".menu-button").await;
    browser
        .wait("document.querySelector('#mobile-menu:popover-open')")
        .await;
    browser
        .wait("document.activeElement.closest('#mobile-menu')")
        .await;
    browser.press(ESCAPE).await;
    browser
        .wait("!document.querySelector('#mobile-menu:popover-open')")
        .await;
    browser
        .wait("document.activeElement.matches('.menu-button')")
        .await;
    browser.close().await;
}

/// L'installation et les mesures que seul Chrome expose.
async fn chrome_only(browser: &Browser, url: &str) {
    browser.visit(&format!("{url}/fr/")).await;
    let measures = browser
        .run_async(
            "let lcp = 0, cls = 0; \
             new PerformanceObserver((list) => { for (const e of list.getEntries()) \
             lcp = e.startTime; }).observe({ type: 'largest-contentful-paint', buffered: true }); \
             new PerformanceObserver((list) => { for (const e of list.getEntries()) \
             if (!e.hadRecentInput) cls += e.value; }) \
             .observe({ type: 'layout-shift', buffered: true }); \
             setTimeout(() => done([lcp, cls]), 1000);",
        )
        .await;
    let (lcp, cls) = (measures[0].as_f64().unwrap(), measures[1].as_f64().unwrap());
    println!("LCP {lcp:.0} ms (objectif 2500), CLS {cls:.3} (objectif 0,1)");
    assert!(lcp > 0.0 && lcp <= 2500.0, "LCP : {lcp}");
    assert!(cls <= 0.1, "CLS : {cls}");

    browser.wait("navigator.serviceWorker.controller").await;
    let body = json!({ "cmd": "Page.getInstallabilityErrors", "params": {} });
    let reply = browser.post("/goog/cdp/execute", body).await;
    let errors: Vec<&Value> = reply["installabilityErrors"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["errorId"] != "in-incognito")
        .collect();
    assert!(errors.is_empty(), "installation : {errors:?}");
}

#[tokio::test]
#[ignore = "demande un pilote WebDriver et le bundle WebAssembly"]
async fn the_site_works_in_a_browser() {
    let name = std::env::var("BROWSER").unwrap_or_else(|_| "firefox".to_owned());
    let mut preview = Preview::start();
    let url = preview.url.clone();
    let browser = Browser::open(match name.as_str() {
        "chrome" => json!({
            "browserName": "chrome",
            "goog:chromeOptions": { "args": ["--headless=new", "--no-sandbox"] }
        }),
        "firefox" => json!({
            "browserName": "firefox",
            "moz:firefoxOptions": { "args": ["-headless"] }
        }),
        "safari" => json!({ "browserName": "safari" }),
        other => panic!("navigateur inconnu : {other}"),
    })
    .await;

    // Le cache d'une ancienne version, que le service worker doit supprimer.
    browser.visit(&format!("{url}/robots.txt")).await;
    browser
        .run_async("caches.open('personal-website-old').then(() => done(true));")
        .await;

    // Safari ne place pas les liens dans l'ordre de tabulation par défaut.
    if name != "safari" {
        browser.visit(&format!("{url}/fr/")).await;
        browser.press(TAB).await;
        browser
            .wait("document.activeElement.matches('.skip')")
            .await;
    }
    motion(&browser, &url).await;
    navigation(&browser, &url).await;
    islands(&browser, &url).await;
    if name == "chrome" {
        chrome_only(&browser, &url).await;
    }
    offline(&browser, &mut preview).await;
    browser.close().await;

    if name == "firefox" {
        let preview = Preview::start();
        phone(&preview.url).await;
    }
}
