// Les scènes 3D d'Atlas. `<atlas-scene data-scene="…">` se dessine en WebGL ;
// quand un composant vivant change la scène, les formes glissent vers leur
// nouvelle place. Sans WebGL, la page montre le contenu de secours.
(() => {
  "use strict";
  if (customElements.get("atlas-scene")) return;
  const calme = matchMedia("(prefers-reduced-motion: reduce)");
  const RAD = Math.PI / 180;

  // --- Matrices 4 × 4, rangées par colonnes ---

  const fois = (a, b) => {
    const m = new Float32Array(16);
    for (let c = 0; c < 4; c++)
      for (let l = 0; l < 4; l++)
        m[c * 4 + l] = a[l] * b[c * 4] + a[4 + l] * b[c * 4 + 1] + a[8 + l] * b[c * 4 + 2] + a[12 + l] * b[c * 4 + 3];
    return m;
  };
  const perspective = (angle, rapport, pres, loin) => {
    const f = 1 / Math.tan(angle / 2);
    return new Float32Array([f / rapport, 0, 0, 0, 0, f, 0, 0, 0, 0, (loin + pres) / (pres - loin), -1, 0, 0, (2 * loin * pres) / (pres - loin), 0]);
  };
  const carree = (r, pres, loin) => new Float32Array([1 / r, 0, 0, 0, 0, 1 / r, 0, 0, 0, 0, 2 / (pres - loin), 0, 0, 0, (loin + pres) / (pres - loin), 1]);
  const norme = (v) => {
    const l = Math.hypot(...v) || 1;
    return v.map((x) => x / l);
  };
  const croix = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
  const point = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  function regarder(oeil, cible) {
    const z = norme(oeil.map((v, i) => v - cible[i]));
    const x = norme(croix(Math.abs(z[1]) > 0.999 ? [0, 0, 1] : [0, 1, 0], z));
    const y = croix(z, x);
    return new Float32Array([x[0], y[0], z[0], 0, x[1], y[1], z[1], 0, x[2], y[2], z[2], 0, -point(x, oeil), -point(y, oeil), -point(z, oeil), 1]);
  }
  // Tourne autour de Z, puis X, puis Y : une forme penchée se fait encore pivoter.
  function poser(p, r, s) {
    const [cx, sx, cy, sy, cz, sz] = r.flatMap((d) => [Math.cos(d * RAD), Math.sin(d * RAD)]);
    return new Float32Array([
      s * (cy * cz + sy * sx * sz), s * cx * sz, s * (cy * sx * sz - sy * cz), 0,
      s * (sy * sx * cz - cy * sz), s * cx * cz, s * (sy * sz + cy * sx * cz), 0,
      s * sy * cx, -s * sx, s * cy * cx, 0,
      p[0], p[1], p[2], 1,
    ]);
  }

  // --- Formes : positions, normales, triangles ---

  // Un profil [rayon, hauteur] tourné autour de l'axe vertical. Un angle net du
  // profil reste net, une courbe reste douce.
  function tourner(profil) {
    const tours = 56;
    const pos = [];
    const nor = [];
    const tri = [];
    const pentes = profil.slice(1).map(([r, y], i) => norme([y - profil[i][1], profil[i][0] - r]));
    const doux = (i, j) => pentes[j] && pentes[i][0] * pentes[j][0] + pentes[i][1] * pentes[j][1] > 0.8;
    pentes.forEach((n, i) => {
      const bout = (j) => (doux(i, j) ? norme([n[0] + pentes[j][0], n[1] + pentes[j][1]]) : n);
      const debut = pos.length / 3;
      for (let t = 0; t <= tours; t++) {
        const a = (t / tours) * 2 * Math.PI;
        const [c, s] = [Math.cos(a), Math.sin(a)];
        for (const [[r, y], m] of [[profil[i], bout(i - 1)], [profil[i + 1], bout(i + 1)]]) {
          pos.push(r * c, y, r * s);
          nor.push(m[0] * c, m[1], m[0] * s);
        }
      }
      for (let t = 0; t < tours; t++) {
        const k = debut + t * 2;
        tri.push(k, k + 1, k + 2, k + 1, k + 3, k + 2);
      }
    });
    return { pos, nor, tri };
  }
  function boite([l, h, p, rond = 0]) {
    const demi = [l / 2, h / 2, p / 2];
    const r = Math.min(rond, ...demi);
    // Les arêtes arrondies demandent des points ; une boîte nette, huit coins.
    const pas = r > 0 ? [-1, -0.92, -0.71, -0.38, 0, 0, 0.38, 0.71, 0.92, 1] : [-1, 1];
    const pos = [];
    const nor = [];
    const tri = [];
    for (let axe = 0; axe < 3; axe++)
      for (const sens of [-1, 1]) {
        const [u, v] = [(axe + 1) % 3, (axe + 2) % 3];
        const debut = pos.length / 3;
        pas.forEach((a, i) =>
          pas.forEach((b, j) => {
            const n = [0, 0, 0];
            const coeur = [0, 0, 0];
            const cote = (k) => (k < pas.length / 2 ? -1 : 1);
            n[axe] = sens;
            coeur[axe] = sens * (demi[axe] - r);
            n[u] = r > 0 ? a : 0;
            n[v] = r > 0 ? b : 0;
            coeur[u] = cote(i) * (demi[u] - r);
            coeur[v] = cote(j) * (demi[v] - r);
            const m = norme(n);
            for (let k = 0; k < 3; k++) pos.push(coeur[k] + m[k] * r);
            nor.push(...m);
          }),
        );
        const n = pas.length;
        for (let i = 0; i < n - 1; i++)
          for (let j = 0; j < n - 1; j++) {
            const k = debut + i * n + j;
            if (sens > 0) tri.push(k, k + n, k + 1, k + 1, k + n, k + n + 1);
            else tri.push(k, k + 1, k + n, k + 1, k + n + 1, k + n);
          }
      }
    return { pos, nor, tri };
  }
  function anneau([rayon, trait]) {
    const [N, M] = trait < rayon / 50 ? [200, 6] : [72, 20];
    const pos = [];
    const nor = [];
    const tri = [];
    for (let i = 0; i <= N; i++)
      for (let j = 0; j <= M; j++) {
        const [a, b] = [(i / N) * 2 * Math.PI, (j / M) * 2 * Math.PI];
        const n = [Math.cos(a) * Math.cos(b), Math.sin(b), Math.sin(a) * Math.cos(b)];
        pos.push(rayon * Math.cos(a) + trait * n[0], trait * n[1], rayon * Math.sin(a) + trait * n[2]);
        nor.push(...n);
        if (i < N && j < M) {
          const k = i * (M + 1) + j;
          tri.push(k, k + 1, k + M + 1, k + 1, k + M + 2, k + M + 1);
        }
      }
    return { pos, nor, tri };
  }
  const FORMES = {
    boite,
    anneau,
    sphere: ([r]) => tourner(Array.from({ length: 33 }, (_, i) => [r * Math.sin((i / 32) * Math.PI), -r * Math.cos((i / 32) * Math.PI)])),
    cylindre: ([bas, h, haut]) => tourner([[0, -h / 2], [bas, -h / 2], [haut, h / 2], [0, h / 2]]),
    tournage: tourner,
  };

  // --- Programmes de la carte graphique ---

  const SOMMET = `#version 300 es
in vec3 pos; in vec3 nor;
uniform mat4 modele, vue, ombre;
out vec3 lieu, ici, vers; out vec4 dansOmbre;
void main() {
  vec4 m = modele * vec4(pos, 1.);
  lieu = m.xyz; ici = pos; vers = mat3(modele) * nor;
  dansOmbre = ombre * m;
  gl_Position = vue * m;
}`;
  const FACETTE = `#version 300 es
precision highp float; precision highp sampler2DShadow;
in vec3 lieu, ici, vers; in vec4 dansOmbre;
uniform vec3 couleur, seconde, soleil, oeil, ciel, terre, rayons;
uniform float eclat, brillance, opacite, rayon; uniform int motif;
uniform sampler2DShadow carte;
out vec4 sortie;
float hasard(vec3 p) { p = fract(p * .3183099 + .1); p *= 17.; return fract(p.x * p.y * p.z * (p.x + p.y + p.z)); }
float bruit(vec3 p) {
  vec3 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(mix(hasard(i), hasard(i + vec3(1,0,0)), f.x), mix(hasard(i + vec3(0,1,0)), hasard(i + vec3(1,1,0)), f.x), f.y),
             mix(mix(hasard(i + vec3(0,0,1)), hasard(i + vec3(1,0,1)), f.x), mix(hasard(i + vec3(0,1,1)), hasard(i + vec3(1,1,1)), f.x), f.y), f.z);
}
float nuages(vec3 p) { return bruit(p) * .5 + bruit(p * 2.1) * .27 + bruit(p * 4.3) * .15 + bruit(p * 8.7) * .08; }
float eclaire(vec3 n) {
  vec3 q = dansOmbre.xyz / dansOmbre.w * .5 + .5;
  if (any(lessThan(q, vec3(0.))) || any(greaterThan(q, vec3(1.)))) return 1.;
  float d = q.z - .0012 - .003 * (1. - max(dot(n, soleil), 0.)), s = 0.;
  vec2 pas = 1.4 / vec2(textureSize(carte, 0));
  for (int x = -2; x <= 2; x++) for (int y = -2; y <= 2; y++) s += texture(carte, vec3(q.xy + vec2(x, y) * pas, d));
  return s / 25.;
}
void main() {
  vec3 n = normalize(vers), v = normalize(oeil - lieu), h = normalize(v + soleil), teinte = couleur;
  if (dot(n, v) < -.15) n = -n;
  vec3 p = ici / max(rayon, .001);
  if (motif == 1) teinte = mix(couleur, seconde, smoothstep(.3, .7, .5 + .5 * sin(p.y * 15. + nuages(p * vec3(2., 5., 2.)) * 5.)));
  if (motif == 2) teinte = mix(couleur, seconde, smoothstep(.47, .53, nuages(p * 2.4 + 3.)));
  float jour = max(dot(n, soleil), 0.);
  jour *= jour > 0. ? eclaire(n) : 0.;
  float poli = mix(8., 220., brillance), reflet = pow(max(dot(n, h), 0.), poli) * (poli + 8.) / 26. * brillance * brillance;
  float bord = pow(1. - max(dot(n, v), 0.), 4.);
  vec3 c = teinte * (mix(terre, ciel, n.y * .5 + .5) + rayons * jour) + rayons * reflet * jour + ciel * bord * (.12 + brillance * .5);
  c = mix(c, teinte * 1.25, eclat);
  c = mix(c, 1. - .2 * exp(-(c - .8) * 5.), step(.8, c));
  sortie = vec4(pow(c, vec3(1. / 2.2)) * opacite, opacite);
}`;
  const PROFONDEUR = [`#version 300 es
in vec3 pos; uniform mat4 modele, vue;
void main() { gl_Position = vue * modele * vec4(pos, 1.); }`, `#version 300 es
precision mediump float; void main() {}`];
  // Une lueur ronde autour de ce qui éclaire, et les étoiles.
  const LUEUR = [`#version 300 es
in vec3 pos; uniform mat4 vue; uniform vec3 centre, droite, haut; uniform float portee, points;
out vec2 coin; out float force;
void main() {
  coin = pos.xy; force = 1.;
  if (points > 0.) { force = pos.z; vec4 p = vue * vec4(centre + vec3(cos(pos.x) * cos(pos.y), sin(pos.y), sin(pos.x) * cos(pos.y)) * portee, 1.); gl_Position = p; gl_PointSize = points * (.6 + pos.z * 1.6); return; }
  gl_Position = vue * vec4(centre + (droite * pos.x + haut * pos.y) * portee, 1.);
}`, `#version 300 es
precision highp float; in vec2 coin; in float force; uniform vec3 couleur; uniform float points; out vec4 sortie;
void main() {
  float d = length(points > 0. ? gl_PointCoord * 2. - 1. : coin);
  float a = points > 0. ? smoothstep(1., .2, d) * force : pow(max(1. - d, 0.), 2.6) * .9;
  sortie = vec4(couleur * a, 0.);
}`];

  function assembler(gl, [sommet, facette]) {
    const p = gl.createProgram();
    for (const [genre, texte] of [[gl.VERTEX_SHADER, sommet], [gl.FRAGMENT_SHADER, facette]]) {
      const s = gl.createShader(genre);
      gl.shaderSource(s, texte);
      gl.compileShader(s);
      gl.attachShader(p, s);
    }
    gl.bindAttribLocation(p, 0, "pos");
    gl.bindAttribLocation(p, 1, "nor");
    gl.linkProgram(p);
    if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(p) || "programme refusé");
    const u = {};
    for (let i = 0; i < gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i++) {
      const { name } = gl.getActiveUniform(p, i);
      u[name] = gl.getUniformLocation(p, name);
    }
    return { p, u };
  }

  // Une couleur du web, en lumière linéaire.
  function teinte(ecrite = "#cccccc") {
    let h = ecrite.replace("#", "");
    if (h.length === 3) h = [...h].map((c) => c + c).join("");
    const n = parseInt(h, 16) || 0;
    return [n >> 16, (n >> 8) & 255, n & 255].map((v) => (v / 255) ** 2.2);
  }

  const DEPART = { angle: 30, hauteur: 25, distance: 10, cible: [0, 0, 0], soleil: [4, 7, 5], jour: "#ffffff", force: 1, ciel: "#ffffff", ambiance: 0.45, tourne: 0, etoiles: 0 };

  class Scene extends HTMLElement {
    static observedAttributes = ["data-scene"];

    connectedCallback() {
      if (this.gl) return this.reprendre();
      this.attachShadow({ mode: "open" }).innerHTML = `<style>
        :host { display: block; position: relative; min-height: 240px; }
        canvas { position: absolute; inset: 0; width: 100%; height: 100%; touch-action: pan-y; cursor: grab; }
        canvas:active { cursor: grabbing; }
        button { position: absolute; right: 12px; bottom: 12px; padding: 8px 14px; border: 1px solid; border-radius: 99px; background: rgb(255 255 255 / .9); color: #15171c; font: inherit; font-size: 14px; cursor: pointer; }
        button:focus-visible { outline: 3px solid #1a73e8; outline-offset: 2px; }
        [hidden] { display: none; }
      </style><slot></slot><canvas hidden></canvas><button type="button" hidden></button>`;
      this.toile = this.shadowRoot.querySelector("canvas");
      this.bouton = this.shadowRoot.querySelector("button");
      try {
        this.preparer();
      } catch (cause) {
        console.warn("Atlas : la scène 3D ne peut pas se dessiner ici", cause);
        return;
      }
      this.shadowRoot.querySelector("slot").hidden = true;
      this.toile.hidden = false;
      this.lire();
      this.gestes();
      this.regard = new IntersectionObserver(([e]) => {
        this.vue = e.isIntersecting;
        this.reveiller();
      });
      this.taille = new ResizeObserver(() => this.reveiller());
      this.reprendre();
    }

    reprendre() {
      if (!this.regard) return;
      this.regard.observe(this);
      this.taille.observe(this);
    }

    // Une page changée garde parfois l'élément : on attend de voir s'il revient.
    disconnectedCallback() {
      if (this.regard) this.regard.disconnect();
      if (this.taille) this.taille.disconnect();
      queueMicrotask(() => {
        if (this.isConnected || !this.gl) return;
        this.gl.getExtension("WEBGL_lose_context")?.loseContext();
        this.perdue = true;
      });
    }

    attributeChangedCallback(_, avant, apres) {
      if (!this.gl || avant === apres) return;
      this.lire();
      this.reveiller();
    }

    preparer() {
      const gl = this.toile.getContext("webgl2", { antialias: true, alpha: true });
      if (!gl) throw new Error("WebGL 2 absent");
      this.matiere = assembler(gl, [SOMMET, FACETTE]);
      this.creux = assembler(gl, PROFONDEUR);
      this.lueur = assembler(gl, LUEUR);
      this.formes = new Map();
      this.carte = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, this.carte);
      gl.texStorage2D(gl.TEXTURE_2D, 1, gl.DEPTH_COMPONENT24, 2048, 2048);
      for (const [cle, v] of [["MIN_FILTER", gl.LINEAR], ["MAG_FILTER", gl.LINEAR], ["WRAP_S", gl.CLAMP_TO_EDGE], ["WRAP_T", gl.CLAMP_TO_EDGE], ["COMPARE_MODE", gl.COMPARE_REF_TO_TEXTURE], ["COMPARE_FUNC", gl.LEQUAL]]) {
        gl.texParameteri(gl.TEXTURE_2D, gl[`TEXTURE_${cle}`], v);
      }
      this.cadreOmbre = gl.createFramebuffer();
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.cadreOmbre);
      gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.carte, 0);
      this.gl = gl;
      this.carreau = this.charger({ pos: [-1, -1, 0, 1, -1, 0, -1, 1, 0, 1, 1, 0], nor: Array(12).fill(0), tri: [0, 1, 2, 2, 1, 3] });
      this.toile.addEventListener("webglcontextlost", () => (this.perdue = true));
    }

    charger({ pos, nor, tri }) {
      const gl = this.gl;
      const vao = gl.createVertexArray();
      gl.bindVertexArray(vao);
      [pos, nor].forEach((donnees, i) => {
        gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
        gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(donnees), gl.STATIC_DRAW);
        gl.enableVertexAttribArray(i);
        gl.vertexAttribPointer(i, 3, gl.FLOAT, false, 0, 0);
      });
      gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint32Array(tri), gl.STATIC_DRAW);
      gl.bindVertexArray(null);
      let rayon = 0;
      for (let i = 0; i < pos.length; i += 3) rayon = Math.max(rayon, Math.hypot(pos[i], pos[i + 1], pos[i + 2]));
      return { vao, nombre: tri.length, rayon };
    }

    forme(genre, mesures) {
      const cle = genre + JSON.stringify(mesures);
      if (!this.formes.has(cle)) this.formes.set(cle, this.charger(FORMES[genre](mesures)));
      return this.formes.get(cle);
    }

    // --- Ce que la page demande ---

    lire() {
      // Posé par un programme, l'élément reçoit parfois sa scène juste après.
      if (!this.dataset.scene) return;
      const scene = { ...DEPART, ...JSON.parse(this.dataset.scene) };
      const premiere = !this.reglages;
      const but = {
        angle: scene.angle, hauteur: scene.hauteur, distance: scene.distance, cible: scene.cible,
        soleil: scene.soleil, jour: teinte(scene.jour).map((v) => v * scene.force), ciel: teinte(scene.ciel).map((v) => v * scene.ambiance),
      };
      // Une nouvelle vue demandée par la page l'emporte sur celle du visiteur.
      const vue = JSON.stringify([but.angle, but.hauteur, but.distance, but.cible]);
      if (vue !== this.demandee) this.pousse = [0, 0];
      this.demandee = vue;
      this.reglages = scene;
      this.but = but;
      if (premiere) this.etat = structuredClone(but);
      this.noeuds = this.accorder(this.noeuds || new Map(), scene.formes, premiere);
      this.bouge = scene.tourne !== 0 || this.mobile(scene.formes);
      this.bouton.hidden = !this.bouge;
      this.nommer();
    }

    mobile(formes) {
      return formes.some((f) => f.t || f.f || (f.g && this.mobile(f.g)));
    }

    accorder(anciens, formes, premiere) {
      const noeuds = new Map();
      formes.forEach((f, i) => {
        const cle = f.k ?? `${i}${f.n || "g"}`;
        const but = { p: f.p || [0, 0, 0], r: f.r || [0, 0, 0], s: [f.s ?? 1], c: teinte(f.c), d: teinte(f.d ?? f.c), e: [f.e || 0], o: [f.o ?? 1], h: [f.h || 0] };
        const n = anciens.get(cle) || { etat: { ...structuredClone(but), s: premiere ? but.s : [0] }, sens: 0 };
        n.but = but;
        n.f = f;
        n.part = false;
        n.forme = f.n ? this.forme(f.n, f.v) : null;
        n.enfants = this.accorder(n.enfants || new Map(), f.g || [], premiere);
        noeuds.set(cle, n);
      });
      // Une forme retirée rétrécit avant de disparaître.
      for (const [cle, n] of anciens) {
        if (noeuds.has(cle)) continue;
        n.part = true;
        n.but = { ...n.but, s: [0] };
        noeuds.set(cle, n);
      }
      return noeuds;
    }

    // --- Le visiteur ---

    get arretee() {
      return this.pause ?? calme.matches;
    }

    nommer() {
      this.bouton.textContent = this.arretee ? "Animer la scène" : "Arrêter la scène";
    }

    gestes() {
      this.vitesse = [0, 0];
      this.bouton.addEventListener("click", (e) => {
        e.stopPropagation();
        this.pause = !this.arretee;
        this.nommer();
        this.reveiller();
      });
      this.toile.addEventListener("pointerdown", (e) => {
        this.toile.setPointerCapture(e.pointerId);
        this.tenue = [e.clientX, e.clientY];
      });
      this.toile.addEventListener("pointermove", (e) => {
        if (!this.tenue) return;
        this.vitesse = [(this.tenue[0] - e.clientX) * 0.35, (e.clientY - this.tenue[1]) * 0.25];
        this.tenue = [e.clientX, e.clientY];
        this.pousser();
        this.reveiller();
      });
      for (const fin of ["pointerup", "pointercancel"]) this.toile.addEventListener(fin, () => (this.tenue = null));
      calme.addEventListener("change", () => (this.nommer(), this.reveiller()));
      document.addEventListener("visibilitychange", () => this.reveiller());
    }

    pousser() {
      this.pousse[0] += this.vitesse[0];
      this.pousse[1] = Math.max(2 - this.but.hauteur, Math.min(85 - this.but.hauteur, this.pousse[1] + this.vitesse[1]));
    }

    // --- Dessiner ---

    reveiller() {
      if (this.attente || this.perdue || !this.reglages || !this.vue || document.hidden) return;
      this.attente = requestAnimationFrame((t) => {
        this.attente = 0;
        const pas = Math.min((t - (this.avant ?? t)) / 1000, 0.05);
        this.avant = t;
        const encore = this.avancer(pas);
        this.dessiner();
        if (encore) this.reveiller();
        else this.avant = undefined;
      });
    }

    avancer(pas) {
      const part = calme.matches ? 1 : 1 - Math.exp(-pas * 5);
      let encore = this.avant === undefined || pas === 0;
      const glisser = (etat, but) => {
        for (const cle in but) {
          if (!Array.isArray(but[cle])) {
            const reste = but[cle] - etat[cle];
            etat[cle] += reste * part;
            if (Math.abs(reste) > 0.002) encore = true;
            continue;
          }
          but[cle].forEach((v, i) => {
            const reste = v - etat[cle][i];
            etat[cle][i] = Math.abs(reste) > 0.0005 ? etat[cle][i] + reste * part : v;
            if (Math.abs(reste) > 0.0005) encore = true;
          });
        }
      };
      glisser(this.etat, this.but);
      const anime = this.bouge && !this.arretee;
      if (anime) {
        this.heure = (this.heure || 0) + pas;
        if (!this.tenue) this.pousse[0] += this.reglages.tourne * pas;
        encore = true;
      }
      if (!this.tenue && Math.hypot(...this.vitesse) > 0.02) {
        this.vitesse = this.vitesse.map((v) => v * Math.exp(-pas * 4));
        this.pousser();
        encore = true;
      }
      const visiter = (noeuds) => {
        for (const [cle, n] of noeuds) {
          glisser(n.etat, n.but);
          if (anime) n.sens += (n.f.t || 0) * 360 * pas;
          if (n.part && n.etat.s[0] < 0.01) noeuds.delete(cle);
          else visiter(n.enfants);
        }
      };
      visiter(this.noeuds);
      return encore;
    }

    // Les formes à plat, chacune avec sa matrice.
    etaler(noeuds, parent, visibles) {
      for (const n of noeuds.values()) {
        const { p, r, s, c, d, e, o, h } = n.etat;
        const vague = n.f.f ? Math.sin((this.heure || 0) * 1.6 + p[0] + p[2]) * n.f.f : 0;
        const m = fois(parent, poser([p[0], p[1] + vague, p[2]], [r[0], r[1] + n.sens, r[2]], s[0]));
        if (n.forme) visibles.push({ m, forme: n.forme, c, d, e: e[0], o: o[0], h: h[0], b: n.f.b ?? 0.3, motif: { bandes: 1, taches: 2 }[n.f.m] || 0 });
        this.etaler(n.enfants, m, visibles);
      }
      return visibles;
    }

    dessiner() {
      const gl = this.gl;
      const { clientWidth: l, clientHeight: h } = this;
      if (!l || !h) return;
      const fin = Math.min(devicePixelRatio || 1, 2);
      if (this.toile.width !== Math.round(l * fin) || this.toile.height !== Math.round(h * fin)) {
        this.toile.width = Math.round(l * fin);
        this.toile.height = Math.round(h * fin);
      }
      const e = this.etat;
      const angle = (e.angle + this.pousse[0]) * RAD;
      const leve = (e.hauteur + this.pousse[1]) * RAD;
      // Sur un écran étroit, on recule pour garder la scène entière.
      const loin = e.distance * Math.max(1, 1.15 / (l / h));
      const oeil = [e.cible[0] + loin * Math.cos(leve) * Math.sin(angle), e.cible[1] + loin * Math.sin(leve), e.cible[2] + loin * Math.cos(leve) * Math.cos(angle)];
      const regard = regarder(oeil, e.cible);
      const formes = this.etaler(this.noeuds, poser([0, 0, 0], [0, 0, 0], 1), []);
      let portee = 1;
      for (const { m, forme, h } of formes) {
        const echelle = Math.hypot(m[0], m[1], m[2]);
        portee = Math.max(portee, Math.hypot(m[12], m[13], m[14]) + (forme.rayon + h) * echelle);
      }
      const vue = fois(perspective(32 * RAD, l / h, Math.max(loin / 100, 0.02), loin + portee * 2 + 10), regard);
      const soleil = norme(e.soleil);
      const champ = Math.min(portee, loin * 1.5);
      const ombre = fois(carree(champ, 0.1, champ * 4), regarder(e.cible.map((v, i) => v + soleil[i] * champ * 2), e.cible));

      gl.enable(gl.DEPTH_TEST);
      gl.disable(gl.BLEND);
      gl.depthMask(true);
      gl.bindFramebuffer(gl.FRAMEBUFFER, this.cadreOmbre);
      gl.viewport(0, 0, 2048, 2048);
      gl.clear(gl.DEPTH_BUFFER_BIT);
      gl.useProgram(this.creux.p);
      gl.uniformMatrix4fv(this.creux.u.vue, false, ombre);
      for (const f of formes) {
        // Une vitre et une source de lumière ne font pas d'ombre.
        if (f.o < 0.9 || f.e > 0.5) continue;
        gl.uniformMatrix4fv(this.creux.u.modele, false, f.m);
        gl.bindVertexArray(f.forme.vao);
        gl.drawElements(gl.TRIANGLES, f.forme.nombre, gl.UNSIGNED_INT, 0);
      }

      gl.bindFramebuffer(gl.FRAMEBUFFER, null);
      gl.viewport(0, 0, this.toile.width, this.toile.height);
      gl.clearColor(0, 0, 0, 0);
      gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
      gl.bindTexture(gl.TEXTURE_2D, this.carte);
      if (this.reglages.etoiles) this.semer(vue, e.cible, loin + portee, fin);
      const { p, u } = this.matiere;
      gl.useProgram(p);
      gl.uniformMatrix4fv(u.vue, false, vue);
      gl.uniformMatrix4fv(u.ombre, false, ombre);
      gl.uniform3fv(u.soleil, soleil);
      gl.uniform3fv(u.oeil, oeil);
      gl.uniform3fv(u.ciel, e.ciel);
      gl.uniform3fv(u.terre, e.ciel.map((v) => v * 0.62));
      gl.uniform3fv(u.rayons, e.jour.map((v) => v * 0.8));
      const recul = (f) => Math.hypot(f.m[12] - oeil[0], f.m[13] - oeil[1], f.m[14] - oeil[2]);
      const vitres = formes.filter((f) => f.o < 0.99).sort((a, b) => recul(b) - recul(a));
      for (const f of [...formes.filter((f) => f.o >= 0.99), ...vitres]) {
        if (f === vitres[0]) {
          gl.enable(gl.BLEND);
          gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
          gl.depthMask(false);
        }
        gl.uniformMatrix4fv(u.modele, false, f.m);
        gl.uniform3fv(u.couleur, f.c);
        gl.uniform3fv(u.seconde, f.d);
        gl.uniform1f(u.eclat, f.e);
        gl.uniform1f(u.brillance, f.b);
        gl.uniform1f(u.opacite, f.o);
        gl.uniform1f(u.rayon, f.forme.rayon);
        gl.uniform1i(u.motif, f.motif);
        gl.bindVertexArray(f.forme.vao);
        gl.drawElements(gl.TRIANGLES, f.forme.nombre, gl.UNSIGNED_INT, 0);
      }
      const halos = formes.filter((f) => f.h > 0.01);
      if (halos.length) {
        this.allumer(vue);
        gl.uniform3f(this.lueur.u.droite, regard[0], regard[4], regard[8]);
        gl.uniform3f(this.lueur.u.haut, regard[1], regard[5], regard[9]);
        gl.uniform1f(this.lueur.u.points, 0);
        gl.bindVertexArray(this.carreau.vao);
        for (const f of halos) {
          gl.uniform3f(this.lueur.u.centre, f.m[12], f.m[13], f.m[14]);
          gl.uniform1f(this.lueur.u.portee, f.h * Math.hypot(f.m[0], f.m[1], f.m[2]));
          gl.uniform3fv(this.lueur.u.couleur, f.c.map((v) => v * f.e));
          gl.drawElements(gl.TRIANGLES, 6, gl.UNSIGNED_INT, 0);
        }
      }
      gl.depthMask(true);
      gl.bindVertexArray(null);
    }

    allumer(vue) {
      const gl = this.gl;
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.depthMask(false);
      gl.useProgram(this.lueur.p);
      gl.uniformMatrix4fv(this.lueur.u.vue, false, vue);
    }

    // Des étoiles toujours aux mêmes places.
    semer(vue, centre, loin, fin) {
      const gl = this.gl;
      if (!this.etoiles) {
        const pos = [];
        let g = 7;
        const hasard = () => (g = (g * 16807) % 2147483647) / 2147483647;
        for (let i = 0; i < this.reglages.etoiles; i++) pos.push(hasard() * 2 * Math.PI, Math.asin(hasard() * 2 - 1), hasard() ** 3);
        this.etoiles = this.charger({ pos, nor: pos, tri: [0] });
        this.etoiles.compte = pos.length / 3;
      }
      this.allumer(vue);
      gl.uniform3fv(this.lueur.u.centre, centre);
      gl.uniform1f(this.lueur.u.portee, loin);
      gl.uniform1f(this.lueur.u.points, 2.2 * fin);
      gl.uniform3f(this.lueur.u.couleur, 0.9, 0.93, 1);
      gl.bindVertexArray(this.etoiles.vao);
      gl.drawArrays(gl.POINTS, 0, this.etoiles.compte);
      gl.disable(gl.BLEND);
      gl.depthMask(true);
    }
  }
  customElements.define("atlas-scene", Scene);
})();
