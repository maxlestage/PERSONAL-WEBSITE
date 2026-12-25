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

  const THEME = "portfolio-theme";

  const applyTheme = (theme) => {
    root.dataset.theme = theme;
    document
      .querySelector('meta[name="theme-color"]')
      ?.setAttribute("content", theme === "light" ? "#f7f7fb" : "#090A10");
  };

  // Le stockage peut être refusé : le thème change alors pour cette page seulement.
  try {
    if (localStorage.getItem(THEME) === "light") {
      applyTheme("light");
    }
  } catch {}

  const toggleTheme = () => {
    const theme = root.dataset.theme === "light" ? "dark" : "light";
    applyTheme(theme);
    try {
      localStorage.setItem(THEME, theme);
    } catch {}
  };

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
    matchMedia("(min-width: 64rem)").addEventListener("change", (event) => {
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
