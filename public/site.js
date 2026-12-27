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

  const toggleTheme = () => {
    const theme = root.dataset.theme === "dark" ? "light" : "dark";
    applyTheme(theme);
    try {
      localStorage.setItem(THEME, theme);
    } catch {}
  };

  // Le mouvement : seulement s'il est accepté. `motion` est posé avant l'affichage, pour
  // que rien ne saute. La liste est la même que dans `animations.css`.
  const REVEAL = [
    ".block > h2",
    ".intro h2",
    ".quote",
    ".entry",
    ".records li",
    ".brief li",
    ".figures > div",
    ".home-summary li",
    ".card",
    ".facts > div",
    ".timeline > li",
    ".bullets li",
    ".next li",
    ".gallery figure",
  ].join();
  const moving = matchMedia("(prefers-reduced-motion: no-preference)").matches;
  root.classList.toggle("motion", moving);

  // Un nombre de l'accueil compte jusqu'à sa valeur.
  const countUp = (element) => {
    const total = Number(element.textContent);
    const start = performance.now();
    const tick = (now) => {
      const progress = Math.min(Math.max(now - start, 0) / 1400, 1);
      element.textContent = Math.round(total * (1 - (1 - progress) ** 3));
      if (progress < 1) {
        requestAnimationFrame(tick);
      }
    };
    element.textContent = 0;
    requestAnimationFrame(tick);
  };

  // Chaque élément arrive une fois, quand il entre à l'écran ; ceux qui entrent ensemble
  // se suivent.
  const reveal = () => {
    const observer = new IntersectionObserver(
      (entries) => {
        const entering = entries.filter((entry) => entry.isIntersecting);
        entering.forEach(({ target }, i) => {
          observer.unobserve(target);
          target.style.setProperty("--i", Math.min(i, 6));
          target.classList.add("seen");
          target.querySelectorAll(".figures dd").forEach(countUp);
        });
      },
      { rootMargin: "0px 0px -6% 0px" },
    );
    for (const element of document.querySelectorAll(REVEAL)) {
      observer.observe(element);
    }
  };

  document.addEventListener("DOMContentLoaded", () => {
    if (moving) {
      reveal();
    }

    const pause = document.querySelector("[data-marquee-toggle]");
    pause?.addEventListener("click", () => {
      const paused = pause.getAttribute("aria-pressed") === "true";
      pause.setAttribute("aria-pressed", String(!paused));
    });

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
