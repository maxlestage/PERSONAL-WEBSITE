GitHub Pages publie des fichiers et n'exécute aucun serveur. Ce site est pourtant une application [Paquets](/fr/projets/paquets/), un framework serveur. Les deux se rejoignent au moment de la génération.

## Demander les pages sans ouvrir de port

Paquets fournit un client de test qui interroge l'application en mémoire. Le générateur s'en sert pour récupérer chaque page :

~~~rust
let client = app.test().await;
let response = client.get("/fr/").await;
let html = response.text();
~~~

Chaque route déclarée doit répondre. Une page obligatoire absente arrête la génération.

## Garder la politique de sécurité

GitHub Pages ne permet pas de choisir ses en-têtes HTTP. La politique de sécurité calculée par Paquets est donc recopiée dans une balise `meta` de chaque page.

## Vivre sous un sous-dossier

Le site est publié sous `/PERSONAL-WEBSITE/`. Tous les liens passent par une même configuration, puis un contrôle vérifie que chaque adresse interne mène à un fichier exporté.

## Ce qui reste dans le navigateur

La recherche du catalogue et la carte de l'écosystème sont des îlots WebAssembly. Les autres contenus restent lisibles sans eux.
