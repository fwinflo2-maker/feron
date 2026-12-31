// Le navigateur d'Atlas : pages changées sans rechargement, formulaires et
// composants vivants. Sans lui, liens et formulaires marchent quand même.
(() => {
  "use strict";
  const script = document.currentScript;
  const pages = new Map();
  const FRAICHE = 15000;
  let tour = 0;

  const cle = (n) => (n.nodeType === 1 ? n.id || n.getAttribute("data-cle") : null);
  const pareil = (a, b) => a.nodeType === b.nodeType && a.nodeName === b.nodeName && cle(a) === cle(b);

  // Change `vieux` en `neuf` en gardant les éléments qui n'ont pas bougé : ce
  // qui est tapé, choisi ou défilé reste en place.
  function fondre(vieux, neuf) {
    if (vieux.nodeType !== 1) {
      if (vieux.nodeValue !== neuf.nodeValue) vieux.nodeValue = neuf.nodeValue;
      return;
    }
    for (const { name } of [...vieux.attributes]) {
      if (!neuf.hasAttribute(name)) vieux.removeAttribute(name);
    }
    for (const { name, value } of neuf.attributes) {
      if (vieux.getAttribute(name) !== value) vieux.setAttribute(name, value);
    }
    const actif = vieux === document.activeElement;
    if (vieux.nodeName === "INPUT") {
      if (!actif && vieux.type !== "file") {
        if (vieux.value !== neuf.value) vieux.value = neuf.value;
        vieux.checked = neuf.checked;
      }
      return;
    }
    if (vieux.nodeName === "TEXTAREA") {
      if (!actif && vieux.defaultValue !== neuf.defaultValue) vieux.value = neuf.defaultValue;
      return;
    }
    fondreEnfants(vieux, neuf);
    if (vieux.nodeName === "SELECT" && !actif) vieux.value = neuf.value;
  }

  function fondreEnfants(vieux, neuf) {
    const parCle = new Map();
    for (const n of vieux.childNodes) if (cle(n)) parCle.set(cle(n), n);
    let place = vieux.firstChild;
    for (const voulu of [...neuf.childNodes]) {
      let garde = cle(voulu) ? parCle.get(cle(voulu)) : place;
      if (garde && !pareil(garde, voulu)) garde = null;
      if (!garde) {
        vieux.insertBefore(document.importNode(voulu, true), place);
        continue;
      }
      if (garde === place) place = place.nextSibling;
      else vieux.insertBefore(garde, place);
      fondre(garde, voulu);
    }
    while (place) {
      const suivant = place.nextSibling;
      place.remove();
      place = suivant;
    }
  }

  // Les scènes 3D ont leur propre script, chargé à la première scène.
  let scenes = false;
  function preparerScenes() {
    if (scenes || !document.querySelector("atlas-scene")) return;
    scenes = true;
    const s = document.createElement("script");
    s.src = new URL("scene.js", script.src);
    document.head.append(s);
  }

  const lire = (html) => new DOMParser().parseFromString(html, "text/html");

  function montrer(html) {
    const neuf = lire(html);
    document.title = neuf.title;
    document.documentElement.lang = neuf.documentElement.lang;
    // Les scripts déjà chargés restent : les retirer ne les arrêterait pas.
    const garder = (n) => n.nodeName !== "SCRIPT";
    const tetes = new Map([...document.head.children].filter(garder).map((n) => [n.outerHTML, n]));
    for (const n of [...neuf.head.children].filter(garder)) {
      if (!tetes.delete(n.outerHTML)) document.head.append(document.importNode(n, true));
    }
    for (const n of tetes.values()) n.remove();
    fondre(document.body, neuf.body);
    preparerScenes();
    document.dispatchEvent(new CustomEvent("atlas:page"));
  }

  function animer(changer) {
    const calme = matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (document.startViewTransition && !calme) document.startViewTransition(changer);
    else changer();
  }

  async function chercher(adresse, options) {
    const reponse = await fetch(adresse, { headers: { accept: "text/html" }, ...options });
    const genre = reponse.headers.get("content-type") || "";
    if (!genre.startsWith("text/html")) return null;
    return { adresse: reponse.url, html: await reponse.text() };
  }

  function precharger(adresse) {
    const vue = pages.get(adresse);
    if (vue && performance.now() - vue.date < FRAICHE) return vue.page;
    const page = chercher(adresse).catch(() => null);
    pages.set(adresse, { date: performance.now(), page });
    if (pages.size > 40) pages.delete(pages.keys().next().value);
    return page;
  }

  async function aller(adresse, { retour = false, page = null } = {}) {
    const mien = ++tour;
    document.documentElement.setAttribute("data-charge", "");
    const lue = await (page || precharger(adresse));
    if (mien !== tour) return;
    document.documentElement.removeAttribute("data-charge");
    if (!lue || new URL(lue.adresse).origin !== location.origin) {
      location.href = adresse;
      return;
    }
    const ancre = new URL(adresse, location.href).hash;
    animer(() => {
      if (!retour) {
        history.replaceState({ y: scrollY }, "");
        const vers = lue.adresse + ancre;
        if (vers !== location.href) history.pushState({ y: 0 }, "", vers);
      }
      montrer(lue.html);
      const cible = ancre && document.getElementById(decodeURIComponent(ancre.slice(1)));
      if (cible) cible.scrollIntoView();
      else scrollTo(0, (retour && history.state && history.state.y) || 0);
      // Un lecteur d'écran repart du haut de la nouvelle page.
      if (!retour && !cible) {
        const debut = document.querySelector("main, h1") || document.body;
        if (!debut.hasAttribute("tabindex")) debut.setAttribute("tabindex", "-1");
        debut.focus({ preventScroll: true });
      }
    });
  }

  function lienSuivi(e) {
    const a = e.target.closest && e.target.closest("a[href]");
    if (!a || a.target || a.hasAttribute("download") || a.hasAttribute("data-ordinaire")) return null;
    const vers = new URL(a.href, location.href);
    if (vers.origin !== location.origin) return null;
    // Un fichier du dossier public s'ouvre normalement.
    if (/\.[a-z0-9]{2,5}$/i.test(vers.pathname)) return null;
    if (vers.pathname === location.pathname && vers.search === location.search && vers.hash) return null;
    return vers;
  }

  const sansAncre = (url) => url.href.slice(0, url.href.length - url.hash.length);

  document.addEventListener("click", (e) => {
    if (e.defaultPrevented || e.button || e.metaKey || e.ctrlKey || e.shiftKey || e.altKey) return;
    if (evenement(e, "clic")) return;
    const vers = lienSuivi(e);
    if (!vers) return;
    e.preventDefault();
    aller(sansAncre(vers) + vers.hash, { page: precharger(sansAncre(vers)) });
  });
  for (const geste of ["pointerover", "focusin"]) {
    document.addEventListener(geste, (e) => {
      const vers = lienSuivi(e);
      if (vers && !(navigator.connection && navigator.connection.saveData)) precharger(sansAncre(vers));
    });
  }
  addEventListener("popstate", () => aller(location.href, { retour: true }));
  history.scrollRestoration = "manual";

  document.addEventListener("submit", (e) => {
    const f = e.target;
    if (e.defaultPrevented || evenement(e, "envoi")) return;
    const vers = new URL(f.getAttribute("action") || location.href, location.href);
    if (vers.origin !== location.origin || f.target || f.hasAttribute("data-ordinaire")) return;
    e.preventDefault();
    const champs = new URLSearchParams(new FormData(f, e.submitter));
    if (f.method !== "post") {
      vers.search = champs;
      aller(vers.href);
      return;
    }
    if (f.hasAttribute("data-occupe")) return;
    f.setAttribute("data-occupe", "");
    // Ce qui était préparé a pu changer.
    pages.clear();
    const page = chercher(vers.href, { method: "POST", body: champs }).catch(() => null);
    page.then((lue) => {
      f.removeAttribute("data-occupe");
      // Relancer l'envoi le ferait deux fois : on le dit, sans recommencer.
      if (!lue) alert("L'envoi n'a pas abouti. Vérifiez la connexion, puis réessayez.");
      else aller(lue.adresse, { page });
    });
  });

  // --- Composants vivants ---

  const files = new WeakMap();
  const attentes = new WeakMap();

  // Un événement attend la réponse du précédent : l'état qu'il envoie est le dernier.
  function envoyer(vivant, nom, donnees) {
    const suite = (files.get(vivant) || Promise.resolve()).then(async () => {
      if (!vivant.isConnected) return;
      const corps = {
        vivant: vivant.dataset.vivant,
        etat: vivant.dataset.etat,
        sceau: vivant.dataset.sceau,
        evenement: nom,
        arguments: donnees,
      };
      vivant.setAttribute("aria-busy", "true");
      try {
        const reponse = await fetch("/_atlas/vivant", {
          method: "POST",
          headers: { "content-type": "application/json" },
          body: JSON.stringify(corps),
        });
        // Le site a changé depuis que la page est ouverte.
        if (reponse.status === 409) return location.reload();
        const texte = await reponse.text();
        if (reponse.ok) {
          fondre(vivant, lire(texte).body.firstElementChild);
          preparerScenes();
        } else if (atelier && reponse.status === 500) montrer(texte);
        else console.error(`Atlas : ${texte}`);
      } catch (cause) {
        console.error("Atlas : le site ne répond pas", cause);
      }
      vivant.removeAttribute("aria-busy");
    });
    files.set(vivant, suite);
    return suite;
  }

  function evenement(e, genre) {
    const source = e.target.closest && e.target.closest(`[data-${genre}]`);
    const vivant = source && source.closest("[data-vivant]");
    if (!vivant) return false;
    if (source.disabled) return true;
    const nom = source.getAttribute(`data-${genre}`);
    const donnees = JSON.parse(source.getAttribute("data-arguments") || "[]");
    if (genre === "clic" || genre === "envoi") e.preventDefault();
    if (genre === "envoi") {
      donnees.push(Object.fromEntries(new FormData(source, e.submitter)));
    }
    if (genre !== "saisie") {
      envoyer(vivant, nom, donnees);
      return true;
    }
    donnees.push(source.type === "checkbox" ? source.checked : source.value);
    clearTimeout(attentes.get(source));
    attentes.set(source, setTimeout(() => envoyer(vivant, nom, donnees), 150));
    return true;
  }
  document.addEventListener("input", (e) => evenement(e, "saisie"));

  preparerScenes();

  // --- Atelier : la page suit les fichiers ---

  const atelier = script && script.hasAttribute("data-atelier");
  if (!atelier) return;
  let version = null;
  async function veiller() {
    try {
      const lue = await (await fetch("/_atlas/version")).text();
      if (version !== null && lue !== version) {
        pages.clear();
        const etats = [...document.querySelectorAll("[data-vivant]")].map((v) => ({ ...v.dataset }));
        const page = await chercher(location.href);
        if (page) montrer(page.html);
        // Chaque composant reprend l'état qu'il avait, avec son nouveau code.
        const neufs = [...document.querySelectorAll("[data-vivant]")];
        neufs.forEach((v, i) => {
          if (!etats[i] || etats[i].vivant !== v.dataset.vivant) return;
          Object.assign(v.dataset, etats[i]);
          envoyer(v, null, []);
        });
      }
      version = lue;
    } catch {
      // Le moteur redémarre : on réessaiera.
    }
    setTimeout(veiller, document.hidden ? 2000 : 400);
  }
  veiller();
})();
