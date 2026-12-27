# Maxime Nathan Lestage

Le portfolio de Maxime Nathan Lestage, ingénieur R&D, publié à l'adresse
<https://maxlestage.github.io/PERSONAL-WEBSITE/>.

Un site statique en français, anglais et espagnol, écrit en Rust.
[Paquets](https://github.com/maxlestage/Paquets) rend les pages pendant la génération ;
GitHub Pages ne sert ensuite que des fichiers.

## Organisation

| Dossier | Rôle |
| --- | --- |
| `crates/portfolio-core` | Configuration, chemin de base et routes |
| `crates/portfolio-content` | Lecture et validation des contenus |
| `crates/portfolio-i18n` | Textes de l'interface |
| `crates/portfolio-ui` | Composants, pages et îlots WebAssembly |
| `crates/portfolio-seo` | Métadonnées, JSON-LD, sitemaps et RSS |
| `crates/portfolio-build` | Générateur statique et validation |
| `src/main.rs` | Aperçu local |
| `content/` | Projets, articles, profil et technologies |
| `assets/`, `public/`, `styles/` | Images, fichiers publics et feuilles de style |
| `data/github.json` | Dernières données GitHub valides |
| `tests/` | Tests d'intégration et scénarios navigateur |

Paquets est une dépendance externe : son code n'est ni copié ni modifié ici, et sa
licence s'applique.

## Identité visuelle

Le site reprend l'apparence de <https://maxlestage.github.io/RYVEX/fr/> : papier
`#f5f3ee`, encre `#121212`, accent orange `#e4500e`, filets fins et angles droits. Il
s'ouvre ainsi. Le bouton de thème passe au graphite `#090a10`, avec le violet `#8b5cf6` et
le bleu `#38bdf8`, sans changer les formes.

L'accueil est le CV rédigé, dans la composition de l'accueil de RYVEX : le nom en grand,
la bande sombre, les chiffres, le bandeau, puis onze parties ouvertes par un repère (`§01`)
et une phrase. Ses textes viennent de `content/profile/` ; les phrases d'ouverture sont dans
`Headlines` (`crates/portfolio-i18n`). La page s'imprime comme un CV.

Toutes les couleurs sont dans `styles/tokens.css`. `tests/accessibility.rs` vérifie leurs
valeurs et leurs contrastes, `tests/identity.rs` leur présence sur chaque page publiée.

## Commandes

Il faut Rust stable ; `rust-toolchain.toml` ajoute la cible WebAssembly.

    # Les îlots, dans target/wasm-pkg
    bash scripts/build-wasm.sh

    # L'aperçu : http://127.0.0.1:3000/PERSONAL-WEBSITE/ (PORT change le port)
    cargo run

    # Vérifier sans toucher à dist/
    cargo run -p portfolio-build -- --check

    # Générer dist/ et le rapport dist.report.json
    cargo run -p portfolio-build -- --output dist

Autres options du générateur :

- `--base-path /NOM/` : le chemin de publication, `/PERSONAL-WEBSITE/` par défaut ;
- `--origin https://…` : le domaine de publication ;
- `--refresh-github` : actualise `data/github.json`. En cas d'échec, les dernières
  données valides sont conservées. `GITHUB_TOKEN` est facultatif et n'est jamais publié.

La génération échoue si une page obligatoire manque, si un lien interne est cassé, si un
contenu est invalide ou si le CSS ou le JavaScript dépasse son poids maximal.

## Ajouter un contenu

**Un projet** : créer `content/projects/<slug>.json` sur le modèle de `ryvex.json` et son
logo SVG dans `assets/logos/`. Le champ `status` vaut `prototype`, `development`,
`active`, `maintenance` ou `archived`. `featured` et `order` règlent la mise en avant.
Les captures vont dans `assets/images/` et se déclarent dans `images`, avec leurs
dimensions et leur texte alternatif. `file` donne le fichier de chaque langue ; une langue
absente montre celui d'une autre.

**Un article** : créer `content/articles/<slug>/` avec `meta.json` et un fichier `fr.md`,
`en.md` ou `es.md` par langue. Chaque langue de `meta.json` doit avoir son texte.

**Le profil** : modifier `content/profile/profile.json`. Le champ facultatif `email`
affiche une adresse publique sur la page Contact.

**Le CV** : modifier `content/profile/cv.json`, repris de
<https://github.com/maxlestage/mon-cv-facile>. Expériences et formations s'affichent sur la
page Parcours, le reste sur la page À propos. Chaque texte doit exister en français, en
anglais et en espagnol, sinon la génération échoue. `tests/cv.rs` vérifie que tout est
publié. Les compétences sont dans `content/technologies/technologies.json`.

Une traduction absente est signalée sur la page. Les tests exigent toutefois les trois
langues pour les contenus publiés. `tests/content.rs` et `tests/static_export.rs`
vérifient aussi la liste des projets : les mettre à jour en ajoutant un projet.

N'indiquer que des informations vérifiables, sans statistique ni performance inventée.

## Tests

    cargo fmt --all -- --check
    cargo clippy --workspace --all-targets -- -D warnings
    cargo test --workspace
    cargo audit

Les scénarios navigateur demandent les îlots et un pilote WebDriver sur le port 4444 :

    chromedriver --port=4444 &
    BROWSER=chrome cargo test --test browser -- --ignored

`BROWSER` accepte aussi `firefox` et `safari` (macOS). `scripts/lighthouse.sh` mesure
l'aperçu avec Lighthouse ; Node.js ne sert qu'à cet outil, pas au site.

La CI teste Chrome, Firefox et un écran de téléphone émulé par Chrome.
`.github/workflows/safari.yml` rejoue les scénarios dans Safari sous macOS. Rien de cela
ne couvre :

- Safari sur un iPhone réel et Chrome sur un appareil Android réel ;
- les lecteurs d'écran VoiceOver et NVDA ;
- l'INP, qui se mesure avec de vrais visiteurs.

Ces points se vérifient à la main avant d'affirmer la conformité WCAG 2.2 AA.

### Le vérificateur en Rattle

`tests/rattle/` contrôle l'export avec un programme écrit en
[Rattle](https://github.com/anthropics/rattle) : liens, ancres, balises, pied de page,
parties de l'accueil, animations et présence de chaque projet. Il s'éprouve d'abord sur des
pages abîmées exprès.

    git clone --depth 1 https://github.com/anthropics/rattle ../rattle
    tests/rattle/build.sh ../rattle
    cargo run -p portfolio-build -- --output dist
    tests/rattle/run.sh dist

La première compilation est longue et demande Linux x86-64. Rattle est un aperçu de
recherche : ce test se lance à la main et ne bloque pas la CI. Il est compilé sans preuve
(`--unproved`) ; c'est un test, pas une démonstration.

## Publication

`.github/workflows/ci.yml` vérifie chaque push et chaque pull request.
`.github/workflows/safari.yml` teste Safari à chaque arrivée sur la branche par défaut,
chaque lundi et à la demande. Il ne bloque pas la publication : GitHub n'a pas toujours de
machine macOS libre et annule alors le test, qu'il suffit de relancer.
`.github/workflows/pages.yml` rejoue les vérifications de `ci.yml`, puis publie depuis la
branche par défaut uniquement (`master` aujourd'hui, `main` si elle la remplace).

Réglages du dépôt GitHub :

1. dans **Settings → Pages**, choisir **GitHub Actions** comme source ;
2. si Paquets ou ses dépendances sont privés, ajouter le secret `REPOS_TOKEN`, un jeton
   GitHub en lecture seule sur ces dépôts.

`Cargo.lock` doit être versionné pour verrouiller les dépendances. La CI joint à ses
rapports celui qu'elle a utilisé.

## Licence

Voir [LICENSE](LICENSE).
