//! Le CV publié : chaque information est en ligne, dans les trois langues.

mod common;

use portfolio_build::project_root;
use portfolio_content::Content;
use portfolio_content::cv::Text;
use portfolio_core::{Route, Section, SiteConfig};
use portfolio_i18n::Locale;

/// Les compétences du CV d'origine, séparées par des barres.
const SKILLS: &str = "C|Go|Java|JavaScript|Kotlin|LaTeX|Lua|PHP|Ruby|Rust|Swift|TypeScript|\
    Bootstrap|CSS|Electron.js|HTML|Pinia|React Native|React Router|React Three Fiber|React.js|\
    Recoil.js|Redux|Tauri|Three.js|Vue.js|Actix|Axum|Bun|CodeIgniter|Diesel|Doctrine|Elysia|\
    Express.js|Fastify|hapi|Hono|Koa|Laravel|NestJS|Node.js|Prisma.js|Ruby on Rails|Salvo|SeaORM|\
    Sinatra|Symfony|MongoDB|MySQL|PostgreSQL|Redis|SQLite|Amazon S3|Docker|Git|Heroku|Railway|\
    Render|Arch Linux|Linux Mint|macOS|Omarchy|Ubuntu (Kubuntu, Lubuntu, Xubuntu)|VS Code";

fn content() -> Content {
    Content::load(&project_root().join("content")).unwrap()
}

/// Le HTML avec ses caractères échappés rétablis.
fn decoded(html: &str) -> String {
    let entities = [
        ("&#39;", "'"),
        ("&#x27;", "'"),
        ("&quot;", "\""),
        ("&amp;", "&"),
    ];
    let mut text = html.to_owned();
    for (entity, character) in entities {
        text = text.replace(entity, character);
    }
    text
}

#[tokio::test]
async fn the_whole_cv_is_published_in_three_languages() {
    let (out, _) = common::export("cv", SiteConfig::default()).await;
    let content = content();
    let cv = &content.cv;
    for locale in Locale::ALL {
        let page = |section| {
            let path = Route::Section(section).path(locale);
            let file = out.join(path.trim_start_matches('/')).join("index.html");
            decoded(&std::fs::read_to_string(file).unwrap())
        };
        let check = |page: &str, texts: Vec<&Text>| {
            for text in texts {
                let text = text.get(locale);
                assert!(page.contains(text), "{locale:?} : {text}");
            }
        };

        let career = page(Section::Career);
        let steps = [&cv.experiences, &cv.education, &cv.other_experiences];
        for step in steps.into_iter().flatten() {
            let mut texts = vec![&step.role, &step.period];
            texts.extend(&step.location);
            texts.extend(&step.details);
            check(&career, texts);
            assert!(career.contains(&step.organization));
            for name in &step.stack {
                assert!(career.contains(name), "{locale:?} : {name}");
            }
        }

        // L'accueil est le CV rédigé : le profil, chaque poste raconté et chaque compétence.
        let home = page(Section::Home);
        let mut texts = vec![
            &cv.title,
            &cv.summary,
            &cv.background,
            &cv.rust,
            &cv.before_software,
        ];
        for step in cv.experiences.iter().chain(&cv.education) {
            texts.extend([&step.role, &step.period, step.story.as_ref().unwrap()]);
            texts.extend(&step.location);
            assert!(home.contains(&step.organization));
        }
        for step in &cv.other_experiences {
            texts.extend([&step.role, &step.period]);
            assert!(home.contains(&step.organization));
        }
        for detail in cv.strengths.iter().chain(&cv.languages) {
            texts.extend([&detail.name, &detail.text]);
        }
        texts.extend(&cv.interests);
        check(&home, texts);
        for group in &content.technologies {
            assert!(home.contains(&group.items.join(", ")), "{}", group.id);
        }
        // Le titre de la page est le nom.
        let title = home.split("<h1").nth(1).unwrap();
        let title = title.split("</h1>").next().unwrap();
        for word in content.profile.name.split(' ') {
            assert!(title.contains(word), "{word}");
        }

        let about = page(Section::About);
        let mut texts = vec![&cv.title, &cv.summary, &cv.rust];
        texts.extend(&cv.notes);
        texts.extend(&cv.interests);
        let details = [&cv.facts, &cv.strengths, &cv.languages];
        for detail in details.into_iter().flatten() {
            texts.extend([&detail.name, &detail.text]);
        }
        check(&about, texts);

        let contact = page(Section::Contact);
        for link in &content.profile.links {
            assert!(contact.contains(&link.url), "{}", link.url);
        }
        // Le numéro de téléphone du CV reste privé.
        assert!(!contact.contains("tel:") && !about.contains("tel:"));
    }
}

#[test]
fn the_cv_is_complete() {
    let cv = content().cv;
    let companies: Vec<&str> = cv
        .experiences
        .iter()
        .map(|step| step.organization.as_str())
        .collect();
    assert_eq!(
        companies,
        ["Orange S.A", "Georges SAS", "SportPXL", "Arobiz"]
    );
    assert_eq!(cv.education.len(), 3);
    assert_eq!(cv.other_experiences.len(), 10);
    assert_eq!(cv.strengths.len(), 4);
    assert_eq!(cv.languages.len(), 2);
}

#[test]
fn every_skill_of_the_cv_is_listed_once() {
    let groups = content().technologies;
    let listed: Vec<&String> = groups.iter().flat_map(|g| &g.items).collect();
    for skill in SKILLS.split('|') {
        let count = listed.iter().filter(|name| **name == skill).count();
        assert_eq!(count, 1, "{skill}");
    }
}
