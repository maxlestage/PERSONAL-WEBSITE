GitHub Pages publishes files and runs no server. Yet this site is an application of [Paquets](/en/projects/paquets/), a server framework. The two meet at build time.

## Requesting pages without opening a port

Paquets provides a test client that queries the application in memory. The generator uses it to collect each page:

~~~rust
let client = app.test().await;
let response = client.get("/en/").await;
let html = response.text();
~~~

Every declared route must answer. A missing required page stops the build.

## Keeping the security policy

GitHub Pages does not let a site choose its HTTP headers. The security policy computed by Paquets is therefore copied into a `meta` tag on each page.

## Living in a subfolder

The site is published under `/PERSONAL-WEBSITE/`. All links go through one configuration, then a check verifies that each internal address leads to an exported file.

## What remains in the browser

The catalog search and the ecosystem map are WebAssembly islands. The rest of the content stays readable without them.
