// Le mouvement du site. `site.js` pose la classe `motion` avant l'affichage si le
// visiteur accepte les animations ; ce fichier n'agit que dans ce cas. Tout ce qui tourne
// en boucle s'arrête avec les boutons `data-motion-toggle`.
(() => {
  "use strict";

  const root = document.documentElement;
  if (!root.classList.contains("motion")) {
    return;
  }

  const all = (selector, from = document) => [...from.querySelectorAll(selector)];
  const clamp = (value, low, high) => Math.min(Math.max(value, low), high);
  const make = (name, className) => {
    const element = document.createElement(name);
    element.className = className;
    return element;
  };

  /** Répète `step` à chaque image jusqu'à la fin de `duration`, de 0 à 1. */
  const during = (duration, step) => {
    const start = performance.now();
    const tick = (now) => {
      const progress = clamp((now - start) / duration, 0, 1);
      step(progress);
      if (progress < 1) {
        requestAnimationFrame(tick);
      }
    };
    step(0);
    requestAnimationFrame(tick);
  };

  // --- Les textes ---

  /** Met chaque mot dans son cache, d'où il montera. Les espaces ne changent pas. */
  const splitWords = (element) => {
    if (element.children.length > 0) {
      return;
    }
    let index = 0;
    const parts = element.textContent.split(/(\s+)/).map((part) => {
      if (part.trim() === "") {
        return part;
      }
      const word = make("span", "word");
      const inside = make("span", "word-in");
      inside.textContent = part;
      inside.style.setProperty("--w", index++);
      word.append(inside);
      return word;
    });
    element.replaceChildren(...parts);
  };

  /** Sépare un nom en lettres. Un lecteur d'écran garde le nom entier. */
  const splitLetters = (element, first = 0) => {
    const letters = [...element.textContent].map((character, i) => {
      if (character.trim() === "") {
        return character;
      }
      const letter = make("span", "letter");
      letter.textContent = character;
      letter.style.setProperty("--l", first + i);
      return letter;
    });
    element.replaceChildren(...letters);
    return first + letters.length;
  };

  const SYMBOLS = "/\\<>{}[]=+*#";

  /** Un repère en chasse fixe se déchiffre de gauche à droite. */
  const decode = (element) => {
    const text = element.textContent;
    during(700, (progress) => {
      const known = Math.floor(progress * text.length);
      const noise = [...text.slice(known)].map((character) =>
        character.trim() === ""
          ? character
          : SYMBOLS[Math.floor(Math.random() * SYMBOLS.length)],
      );
      element.textContent = text.slice(0, known) + noise.join("");
    });
  };

  /** Un nombre compte jusqu'à sa valeur. */
  const countUp = (element) => {
    const total = Number(element.textContent);
    during(1400, (progress) => {
      element.textContent = Math.round(total * (1 - (1 - progress) ** 3));
    });
  };

  // --- L'arrivée à l'écran ---

  // La même liste que dans `animations.css` ; `tests/accessibility.rs` les compare.
  const REVEAL = [
    ".block > h2",
    ".intro .eyebrow",
    ".intro h2",
    ".intro .lead",
    ".story p",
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
    ".footer-cta",
    ".footer-giant",
  ].join();

  const arrive = (target, index) => {
    // Une capture se découvre quand elle est là, pas sur un cadre vide.
    const image = target.matches(".gallery figure") && target.querySelector("img");
    if (image && !image.complete) {
      const show = () => arrive(target, index);
      image.addEventListener("load", show, { once: true });
      image.addEventListener("error", show, { once: true });
      image.loading = "eager";
      return;
    }
    target.style.setProperty("--i", Math.min(index, 7));
    all(".badge", target).forEach((badge, i) => {
      badge.style.setProperty("--b", Math.min(i, 12));
    });
    target.classList.add("seen");
    all(".figures dd", target).forEach(countUp);
    all(".intro .eyebrow > span:last-child", target).forEach(decode);
  };

  const reveal = () => {
    // Ceux qui entrent ensemble se suivent.
    const observer = new IntersectionObserver(
      (entries) => {
        entries
          .filter((entry) => entry.isIntersecting)
          .forEach(({ target }, i) => {
            observer.unobserve(target);
            arrive(target, i);
          });
      },
      { rootMargin: "0px 0px -6% 0px" },
    );
    for (const element of all(REVEAL)) {
      observer.observe(element);
    }
  };

  // --- Le champ de traits derrière le nom ---

  const field = (hero, isPaused) => {
    const canvas = make("canvas", "hero-field");
    canvas.setAttribute("aria-hidden", "true");
    hero.prepend(canvas);
    const context = canvas.getContext("2d");
    const pointer = { x: 0, y: 0, force: 0 };
    let width = 0;
    let height = 0;
    let gap = 0;
    let time = 40;
    let last = 0;
    let visible = false;
    let frame = 0;

    const resize = () => {
      const scale = Math.min(devicePixelRatio, 2);
      ({ width, height } = canvas.getBoundingClientRect());
      canvas.width = width * scale;
      canvas.height = height * scale;
      context.setTransform(scale, 0, 0, scale, 0, 0);
      gap = clamp(width / 26, 24, 40);
      draw();
    };

    const draw = () => {
      const colors = getComputedStyle(canvas);
      const quiet = new Path2D();
      const bright = new Path2D();
      for (let y = gap / 2; y < height; y += gap) {
        for (let x = gap / 2; x < width; x += gap) {
          const wave =
            Math.sin(x * 0.006 + time * 0.5) +
            Math.cos(y * 0.008 - time * 0.4) +
            Math.sin((x + y) * 0.004 + time * 0.3);
          let angle = wave * 1.5;
          let length = gap * 0.2;
          const dx = pointer.x - x;
          const dy = pointer.y - y;
          const near = pointer.force * Math.exp(-(dx * dx + dy * dy) / 16000);
          if (near > 0.02) {
            angle += (Math.atan2(dy, dx) + Math.PI / 2 - angle) * near;
            length += gap * 0.32 * near;
          }
          const path = near > 0.35 || Math.abs(wave) > 2.1 ? bright : quiet;
          const across = Math.cos(angle) * length;
          const down = Math.sin(angle) * length;
          path.moveTo(x - across, y - down);
          path.lineTo(x + across, y + down);
        }
      }
      context.clearRect(0, 0, width, height);
      context.lineWidth = 1.5;
      context.strokeStyle = colors.color;
      context.stroke(quiet);
      context.strokeStyle = colors.outlineColor;
      context.stroke(bright);
    };

    const tick = (now) => {
      frame = 0;
      time += Math.min(now - last, 50) / 1000;
      last = now;
      pointer.force *= 0.985;
      draw();
      run();
    };
    const run = () => {
      if (visible && !isPaused() && frame === 0) {
        frame = requestAnimationFrame(tick);
      }
    };

    // Les traits tournent autour du doigt ou de la souris.
    const follow = (event) => {
      const box = canvas.getBoundingClientRect();
      pointer.x = event.clientX - box.left;
      pointer.y = event.clientY - box.top;
      pointer.force = 1;
    };
    hero.addEventListener("pointermove", follow, { passive: true });
    hero.addEventListener("pointerdown", follow, { passive: true });
    new ResizeObserver(resize).observe(canvas);
    new IntersectionObserver(([entry]) => {
      visible = entry.isIntersecting;
      run();
    }).observe(canvas);
    return run;
  };

  // --- Le bandeau suit l'élan du défilement ---

  const momentum = (marquee) => {
    const tracks = all(".marquee-track", marquee);
    let place = scrollY;
    let speed = 0;
    let frame = 0;
    const tick = () => {
      frame = 0;
      const step = scrollY - place;
      place = scrollY;
      speed = speed * 0.92 + clamp(step, -60, 60) * 0.08;
      const still = Math.abs(speed) < 0.05 && step === 0;
      for (const track of tracks) {
        for (const animation of track.getAnimations()) {
          animation.playbackRate = still ? 1 : 1 + Math.abs(speed) * 0.5;
        }
      }
      marquee.style.setProperty("--lean", still ? "0deg" : `${-speed * 0.7}deg`);
      if (!still) {
        frame = requestAnimationFrame(tick);
      }
    };
    addEventListener(
      "scroll",
      () => {
        if (frame === 0) {
          frame = requestAnimationFrame(tick);
        }
      },
      { passive: true },
    );
  };

  // --- Les cartes s'inclinent vers la souris ---

  const tilt = (card) => {
    card.addEventListener("pointermove", (event) => {
      const box = card.getBoundingClientRect();
      const x = (event.clientX - box.left) / box.width - 0.5;
      const y = (event.clientY - box.top) / box.height - 0.5;
      const angle = Math.hypot(x, y) * 9;
      card.style.rotate = angle < 0.1 ? "" : `${-y} ${x} 0 ${angle}deg`;
    });
    card.addEventListener("pointerleave", () => {
      card.style.rotate = "";
    });
  };

  // --- La mise en route ---

  const PAUSE = "portfolio-motion";
  let paused = false;
  // Le stockage peut être refusé : le choix ne vaut alors que pour cette page.
  try {
    paused = localStorage.getItem(PAUSE) === "paused";
  } catch {}

  const toggles = all("[data-motion-toggle]");
  let resume = () => {};
  const applyPause = () => {
    root.classList.toggle("paused", paused);
    for (const button of toggles) {
      button.setAttribute("aria-pressed", String(paused));
    }
    resume();
  };
  for (const button of toggles) {
    button.addEventListener("click", () => {
      paused = !paused;
      applyPause();
      try {
        localStorage.setItem(PAUSE, paused ? "paused" : "running");
      } catch {}
    });
  }

  const title = document.querySelector(".hero h1");
  if (title) {
    title.setAttribute("aria-label", title.textContent.trim());
    all(".line", title).forEach((line) => line.setAttribute("aria-hidden", "true"));
    all(".line-in", title).reduce((first, line) => splitLetters(line, first), 0);
  }
  all(".footer-giant").forEach((name) => splitLetters(name));
  all(".block > h2, .intro h2, .page-head h1, .footer-slogan").forEach(splitWords);

  const hero = document.querySelector(".hero");
  if (hero) {
    resume = field(hero, () => paused);
  }
  all(".marquee").forEach(momentum);
  if (matchMedia("(hover: hover) and (pointer: fine)").matches) {
    all(".card").forEach(tilt);
  }
  applyPause();
  reveal();
  root.dataset.animated = "";
})();
