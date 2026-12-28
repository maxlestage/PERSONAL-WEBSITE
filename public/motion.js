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

  // --- L'ouverture : le nom se compile, puis une lame coupe l'écran en deux ---

  const BOOT = { build: 1050, scan: 600, cut: 220, open: 750 };
  const easeOut = (x) => 1 - (1 - x) ** 4;
  const easeInOut = (x) => (x < 0.5 ? 8 * x ** 4 : 1 - (2 - 2 * x) ** 4 / 2);

  /** Écrit chaque mot sur toute la largeur, en lettres géantes. */
  const poster = (words, area, scale, color, family) => {
    const mask = document.createElement("canvas");
    mask.width = innerWidth * scale;
    mask.height = innerHeight * scale;
    const context = mask.getContext("2d", { willReadFrequently: true });
    const gap = area.height * 0.03;
    const row = (area.height - gap * (words.length - 1)) / words.length;
    context.fillStyle = color;
    context.font = `800 200px ${family}`;
    words.forEach((word, i) => {
      const size = context.measureText(word);
      const left = size.actualBoundingBoxLeft;
      const top = size.actualBoundingBoxAscent;
      const wide = area.width / (left + size.actualBoundingBoxRight);
      const high = row / (top + size.actualBoundingBoxDescent);
      context.setTransform(
        wide * scale,
        0,
        0,
        high * scale,
        (area.x + left * wide) * scale,
        (area.y + i * (row + gap) + top * high) * scale,
      );
      context.fillText(word, 0, 0);
    });
    return mask;
  };

  /** Les traits : un départ au hasard dans l'écran, une place dans une lettre. */
  const strokes = (mask, area, scale, step) => {
    const pixels = mask.getContext("2d").getImageData(0, 0, mask.width, mask.height).data;
    const found = [];
    for (let y = area.y + step / 2; y < area.y + area.height; y += step) {
      for (let x = area.x + step / 2; x < area.x + area.width; x += step) {
        const at = Math.round(y * scale) * mask.width + Math.round(x * scale);
        if (pixels[at * 4 + 3] > 127) {
          found.push({
            x,
            y,
            fromX: Math.random() * innerWidth,
            fromY: Math.random() * innerHeight,
            turn: (Math.random() - 0.5) * 12,
            bend: (Math.random() - 0.5) * 240,
            wait: ((x - area.x) / area.width) * 0.3 + Math.random() * 0.2,
            hot: Math.random() < 0.12,
          });
        }
      }
    }
    return found;
  };

  const boot = (opened) => {
    const canvas = make("canvas", "boot");
    canvas.setAttribute("aria-hidden", "true");
    document.body.append(canvas);
    root.dataset.boot = "";
    const context = canvas.getContext("2d");
    const style = getComputedStyle(root);
    const [paper, ink, accent, muted] = ["--bg", "--text", "--accent", "--muted"].map(
      (name) => style.getPropertyValue(name).trim(),
    );
    const width = innerWidth;
    const height = innerHeight;
    const scale = Math.min(devicePixelRatio, 2);
    canvas.width = width * scale;
    canvas.height = height * scale;
    const edge = clamp(width * 0.05, 18, 48);
    const area = {
      x: edge,
      y: Math.max(edge, height * 0.06),
      width: width - 2 * edge,
      height: height * 0.94 - Math.max(edge, height * 0.06) - 120,
    };
    const name = document.querySelector(".brand").textContent.trim().toUpperCase();
    const { fontFamily } = getComputedStyle(document.body);
    const mask = poster(name.split(/\s+/), area, scale, ink, fontFamily);
    const step = Math.max(6, Math.sqrt((area.width * area.height) / 4600));
    const parts = strokes(mask, area, scale, step);
    const projects = all(".footer-projects a").map((link) => link.textContent);
    const middle = area.y + area.height / 2;

    const line = (row, verb, text, color) => {
      const y = height - edge - row * 20;
      context.fillStyle = paper;
      context.fillRect(edge - 6, y - 15, 90 + context.measureText(text).width + 6, 20);
      context.fillStyle = color;
      context.fillText(verb, edge, y);
      context.fillStyle = row === 0 ? ink : muted;
      context.fillText(text, edge + 84, y);
    };

    // Le journal, comme celui de Cargo, avec les vrais projets du site.
    const log = (progress) => {
      const total = projects.length;
      const done = Math.min(Math.floor(progress * (total + 1)), total);
      context.font = `600 13px ${style.getPropertyValue("--mono")}`;
      const entries = projects
        .slice(0, Math.min(done + 1, total))
        .map((project, i) => [
          "Compiling",
          `${project.padEnd(12)} ${String(i + 1).padStart(2, "0")}/${total}`,
        ]);
      if (done === total) {
        entries.push(["Finished", name]);
      }
      entries
        .slice(-4)
        .reverse()
        .forEach(([verb, text], row) => line(row, verb, text, accent));
    };

    const swarm = (time) => {
      const quiet = new Path2D();
      const hot = new Path2D();
      for (const part of parts) {
        const progress = easeInOut(clamp((time / BOOT.build - part.wait) / 0.5, 0, 1));
        const away = 1 - progress;
        const arc = Math.sin(progress * Math.PI) * part.bend;
        const drift = away * time * 0.03;
        const x = part.fromX + (part.x - part.fromX) * progress + arc + drift;
        const y = part.fromY + (part.y - part.fromY) * progress - arc * 0.6;
        const angle = -Math.PI / 4 + away * (part.turn + time * 0.004);
        const across = Math.cos(angle) * step * 0.48;
        const down = Math.sin(angle) * step * 0.48;
        const path = part.hot ? hot : quiet;
        path.moveTo(x - across, y - down);
        path.lineTo(x + across, y + down);
      }
      context.lineWidth = Math.max(1.5, step * 0.24);
      context.strokeStyle = ink;
      context.stroke(quiet);
      context.strokeStyle = accent;
      context.stroke(hot);
    };

    /** Une bande de l'affiche, entre `top` et `bottom`, décalée. */
    const slice = (top, bottom, x, y) => {
      context.save();
      context.translate(0, y);
      context.beginPath();
      context.rect(0, top, width, bottom - top);
      context.clip();
      context.fillStyle = paper;
      context.fillRect(0, top, width, bottom - top);
      context.translate(x, 0);
      context.drawImage(mask, 0, 0, width, height);
      log(1);
      context.restore();
    };

    const draw = (time) => {
      context.setTransform(scale, 0, 0, scale, 0, 0);
      context.clearRect(0, 0, width, height);
      const cut = time - BOOT.build - BOOT.scan;
      if (cut < 0) {
        // Les traits s'assemblent, puis un balayage les fond en lettres pleines.
        const scan = easeInOut(clamp((time - BOOT.build) / BOOT.scan, 0, 1));
        const x = scan * (width + 8);
        context.fillStyle = paper;
        context.fillRect(0, 0, width, height);
        swarm(time);
        if (scan > 0) {
          context.fillStyle = paper;
          context.fillRect(0, 0, x, height);
          context.save();
          context.beginPath();
          context.rect(0, 0, x, height);
          context.clip();
          context.drawImage(mask, 0, 0, width, height);
          context.restore();
          context.fillStyle = accent;
          context.fillRect(x - 6, 0, 6, height);
        }
        log(time / (BOOT.build + BOOT.scan * 0.8));
        return;
      }
      // La lame passe, les deux moitiés glissent, puis s'écartent.
      const blade = easeOut(clamp(cut / BOOT.cut, 0, 1));
      const apart = easeInOut(clamp((cut - BOOT.cut) / BOOT.open, 0, 1));
      const shift = blade * width * 0.025;
      const up = -apart * (middle + 10);
      const down = apart * (height - middle + 10);
      slice(0, middle, -shift, up);
      slice(middle, height, shift, down);
      context.fillStyle = accent;
      context.fillRect(0, middle + up - 5, width * blade, 5);
      context.fillRect(width * (1 - blade), middle + down, width * blade, 5);
    };

    const opening = BOOT.build + BOOT.scan + BOOT.cut;
    let start = performance.now();
    let open = false;
    const release = () => {
      if (!open) {
        open = true;
        opened();
      }
    };
    const end = () => {
      release();
      removeEventListener("resize", turned);
      canvas.remove();
    };
    // Un geste passe directement à la coupe.
    const skip = () => {
      start = Math.min(start, performance.now() - BOOT.build - BOOT.scan);
    };
    for (const gesture of ["pointerdown", "keydown", "wheel"]) {
      addEventListener(gesture, skip, { once: true, passive: true });
    }
    // La barre d'adresse d'un téléphone change la hauteur : seule la largeur compte.
    const turned = () => {
      if (innerWidth !== width) {
        end();
      }
    };
    addEventListener("resize", turned);
    const tick = (now) => {
      const time = Math.max(now - start, 0);
      if (!canvas.isConnected) {
        return;
      }
      if (time >= opening) {
        release();
      }
      if (time >= opening + BOOT.open) {
        end();
        return;
      }
      draw(time);
      requestAnimationFrame(tick);
    };
    draw(0);
    requestAnimationFrame(tick);
  };

  /** Les entrées de la page attendent que l'écran s'ouvre. */
  const hold = () => {
    const waiting = document
      .getAnimations()
      .filter(
        (animation) =>
          animation.timeline === document.timeline &&
          animation.effect.getTiming().iterations !== Infinity,
      );
    waiting.forEach((animation) => animation.pause());
    return () => waiting.forEach((animation) => animation.play());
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
  root.dataset.animated = "";
  if (root.classList.contains("opening")) {
    const release = hold();
    boot(() => {
      release();
      reveal();
    });
  } else {
    reveal();
  }
})();
