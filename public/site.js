// Les intégrations du navigateur : langue, thème, menu, îlots et mode hors ligne.
// Chargé dans <head> sans attendre, pour choisir le thème avant l'affichage.
(() => {
  "use strict";

  const script = document.currentScript;
  const base = script.dataset.base;
  const version = new URL(script.src).searchParams.get("v");
  const root = document.documentElement;

  // La racine du site ouvre la langue du navigateur.
  if ("chooseLanguage" in root.dataset) {
    const language = navigator.languages
      .map((tag) => tag.slice(0, 2).toLowerCase())
      .find((code) => ["fr", "en", "es"].includes(code));
    location.replace(`${base}${language || "fr"}/`);
    return;
  }

  // Le site s'ouvre en clair, comme RYVEX. Le numéro a changé avec cette apparence :
  // un choix fait sur l'ancienne ne la masque pas.
  const THEME = "portfolio-theme-2";

  const applyTheme = (theme) => {
    root.dataset.theme = theme;
    document
      .querySelector('meta[name="theme-color"]')
      ?.setAttribute("content", theme === "dark" ? "#090a10" : "#f5f3ee");
  };

  // Le stockage peut être refusé : le thème change alors pour cette page seulement.
  try {
    if (localStorage.getItem(THEME) === "dark") {
      applyTheme("dark");
    }
  } catch {}

  const toggleTheme = ({ currentTarget }) => {
    const theme = root.dataset.theme === "dark" ? "light" : "dark";
    if (root.classList.contains("motion") && document.startViewTransition) {
      // Le nouveau thème s'étend en cercle depuis le bouton.
      const box = currentTarget.getBoundingClientRect();
      root.style.setProperty("--x", `${box.left + box.width / 2}px`);
      root.style.setProperty("--y", `${box.top + box.height / 2}px`);
      document.startViewTransition(() => applyTheme(theme));
    } else {
      applyTheme(theme);
    }
    try {
      localStorage.setItem(THEME, theme);
    } catch {}
  };

  // Le mouvement, s'il est accepté : `motion.js` l'anime. Le rideau s'ouvre en grand à la
  // première page de la visite, puis glisse vite d'une page à l'autre.
  if (matchMedia("(prefers-reduced-motion: no-preference)").matches) {
    let known = false;
    try {
      // Recharger la page rejoue l'ouverture.
      const [entry] = performance.getEntriesByType("navigation");
      known = sessionStorage.getItem("portfolio-opened") !== null && entry?.type !== "reload";
      sessionStorage.setItem("portfolio-opened", "");
    } catch {}
    root.classList.add("motion", known ? "turning" : "opening");
    // Sans `motion.js`, rien ne doit attendre d'être révélé.
    addEventListener("load", () => {
      if (!("animated" in root.dataset)) {
        root.classList.remove("motion", "turning", "opening");
      }
    });
  }

  document.addEventListener("DOMContentLoaded", () => {
    for (const button of document.querySelectorAll("[data-theme-toggle]")) {
      button.addEventListener("click", toggleTheme);
    }

    // Échap, le clic en dehors et le retour du focus sont gérés par le popover.
    const menu = document.getElementById("mobile-menu");
    menu?.addEventListener("toggle", (event) => {
      if (event.newState === "open") {
        menu.querySelector("a")?.focus();
      }
    });
    matchMedia("(min-width: 72rem)").addEventListener("change", (event) => {
      if (event.matches && menu?.matches(":popover-open")) {
        menu.hidePopover();
      }
    });

    if (document.querySelector("active-island")) {
      import(`${base}pkg/portfolio_ui.js?v=${version}`)
        .then((bundle) =>
          bundle.default({
            module_or_path: `${base}pkg/portfolio_ui_bg.wasm?v=${version}`,
          }),
        )
        .catch((error) => console.error(error));
    }
  });

  if ("serviceWorker" in navigator) {
    addEventListener("load", () => {
      navigator.serviceWorker
        .register(`${base}sw.js`)
        .catch((error) => console.warn(error));
    });
  }
})();
