// Le mode hors ligne. Le générateur remplace la configuration ci-dessous.
"use strict";

const CONFIG = "{{config}}";

// Les autres sites de la même origine ont leurs propres caches : ce préfixe évite
// d'y toucher.
const PREFIX = "personal-website-";
const CACHE = PREFIX + CONFIG.version;

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches
      .open(CACHE)
      .then((cache) =>
        cache.addAll(
          CONFIG.precache.map((url) => new Request(url, { cache: "reload" })),
        ),
      )
      .then(() => self.skipWaiting()),
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((names) =>
        Promise.all(
          names
            .filter((name) => name.startsWith(PREFIX) && name !== CACHE)
            .map((name) => caches.delete(name)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  const url = new URL(request.url);
  if (
    request.method !== "GET" ||
    url.origin !== self.location.origin ||
    !url.pathname.startsWith(CONFIG.base)
  ) {
    return;
  }
  // Une adresse avec empreinte ne change jamais de contenu.
  event.respondWith(
    url.searchParams.has("v") ? cacheFirst(event) : networkFirst(event, url),
  );
});

async function download(event, cache, request = event.request) {
  const response = await fetch(request);
  if (response.status === 200 && !response.redirected) {
    event.waitUntil(cache.put(event.request, response.clone()));
  }
  return response;
}

async function cacheFirst(event) {
  const cache = await caches.open(CACHE);
  return (await cache.match(event.request)) || download(event, cache);
}

async function networkFirst(event, url) {
  const cache = await caches.open(CACHE);
  // GitHub Pages laisse le navigateur garder une page dix minutes. « no-cache » lui
  // fait demander s'il y a plus récent : une publication se voit tout de suite.
  const latest = new Request(event.request.url, {
    cache: "no-cache",
    redirect: event.request.redirect,
  });
  try {
    return await download(event, cache, latest);
  } catch (error) {
    const saved = await cache.match(event.request);
    if (saved) {
      return saved;
    }
    if (event.request.mode === "navigate") {
      const language = url.pathname.slice(CONFIG.base.length).split("/")[0];
      const page = CONFIG.offline[language] || CONFIG.offline.fr;
      const offline = await cache.match(page);
      if (offline) {
        return offline;
      }
    }
    throw error;
  }
}
