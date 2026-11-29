// Les SCÈNES de `motion.mjs` : une animation de la référence ou une mesure de l'instantané.
// { id, title, path (ou fonction des identifiants), pre (gestes avant l'enregistrement), gesture (le geste daté),
//   ms (durée gardée), probes [{ name, css, text?, index? }] (tracées image par image), marks [{ name, js }]
//   (première image où l'expression tient), repeat, keys (stockage), account, fresh (redémarrage à chaque prise) }.
//
// LES REPÈRES DE L'INSTANTANÉ (définitions, à rejouer À L'IDENTIQUE côté GPUI) — tous en ms après le geste vu par
// la page (`pointerdown` d'un clic, `keydown`, `mouseover` d'un survol) :
//   route  : l'adresse a changé ;
//   page   : la page d'arrivée a son contenu propre DESSINÉ (pas un squelette) — défini par scène ;
//   fond   : son image principale est décodée et posée (`complete`, `naturalWidth > 0`, grande).
const visible = (css) => `[...document.querySelectorAll(${JSON.stringify(css)})].some((e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0 && getComputedStyle(e).visibility !== "hidden"; })`;
const bigImage = (part, min = 600) => `[...document.querySelectorAll('img[src*=${JSON.stringify(part)}]')].some((i) => i.complete && i.naturalWidth > 0 && i.getBoundingClientRect().width > ${min})`;
const button = (re) => `[...document.querySelectorAll('button, a')].some((b) => ${re}.test((b.innerText || "").trim()) && b.getBoundingClientRect().width > 0)`;
const poster = (row = "Derniers ajouts — Films", index = 1) => ({ css: `section[aria-label^='${row}'] .media-tile`, index });
const hero = "[aria-label='À la une']";
// Les rangées se montent à l'approche : la rangée visée est amenée au centre AVANT le geste (puis le pointeur repose).
const reveal = (row = "Derniers ajouts — Films") => ({ eval: `(document.querySelector("section[aria-label^='${row}']")?.scrollIntoView({ block: "center" }), true)`, wait: Number(process.env.REVEAL_WAIT ?? 1400) });
const adminStay = (s) => JSON.stringify({ server: "http://127.0.0.1:13001", accountId: s.user.Id, profileId: s.user.Id, hasPin: true });

const cardProbes = (row = "Derniers ajouts — Films", index = 1) => [
  { name: "carte", css: `section[aria-label^='${row}'] .media-tile`, index },
  { name: "image", css: `section[aria-label^='${row}'] .media-tile img`, index },
  { name: "plateau", css: `section[aria-label^='${row}'] [role=toolbar]`, index: 0 },
];

export const SCENES = [
  // --- L'INSTANTANÉ (D-3, D-5, D-7, D-8) -----------------------------------------------------------------------
  { id: "instant-clic-fiche", visual: true, crop: false, title: "Clic sur une affiche de l'accueil → la fiche (arrivée, animation)", path: "/", repeat: 5, ms: 2500,
    preAfterRest: [reveal()], gesture: [{ click: poster() }],
    probes: [{ name: "fond", css: "img[src*='Images/Backdrop']" }, { name: "titre", css: "img[src*='Images/Logo']" }, { name: "racine", css: "#root" }],
    marks: [{ name: "route", js: "location.pathname.startsWith('/media/')" },
      { name: "page", js: "location.pathname.startsWith('/media/') && (" + visible("button[aria-label='Télécharger']") + " || !!document.querySelector('h1.sr-only')?.textContent) && " + button("/^(Lecture|Reprendre|Lire)/") },
      { name: "fond", js: "location.pathname.startsWith('/media/') && [...document.querySelectorAll('img[src*=\"Images/Backdrop\"]')].some((i) => i.src.includes(location.pathname.split('/')[2]) && i.complete && i.naturalWidth > 0 && i.getBoundingClientRect().width > 600)" }] },
  { id: "instant-clic-bibliotheque", visual: true, crop: false, title: "Clic sur l'onglet « Films » de la barre → la bibliothèque", path: "/", repeat: 5, ms: 2000,
    gesture: [{ click: { css: "header a, nav a", text: "Films" } }],
    probes: [{ name: "premiere", css: ".media-tile" }, { name: "racine", css: "#root" }],
    marks: [{ name: "route", js: "location.pathname.startsWith('/library/')" }, { name: "page", js: "location.pathname.startsWith('/library/') && " + visible("button[aria-label^='Ordre']") + " && " + visible(".media-tile") }, { name: "fond", js: "location.pathname.startsWith('/library/') && !!document.querySelector(\"button[aria-label^='Ordre']\") && [...document.querySelectorAll('.media-tile img')].slice(0, 6).every((i) => i.complete && i.naturalWidth > 0) && document.querySelectorAll('.media-tile img').length >= 6" }] },
  { id: "instant-ouverture-profil", visual: true, crop: false, reload: true, title: "« Qui regarde ? » → clic sur le profil de l'invité → l'accueil", account: "Knaoxadmin", fresh: true, keepDialogs: true, repeat: 3, ms: 4000,
    gesture: [{ click: { css: "button", index: 1 } }],
    probes: [{ name: "banniere", css: hero }, { name: "racine", css: "#root" }],
    marks: [{ name: "page", js: visible(hero) }, { name: "fond", js: bigImage("Images/Backdrop", 900) }, { name: "rangees", js: visible("section[aria-label^='Derniers ajouts'] .media-tile img") }] },
  { id: "instant-ouverture-lecteur", visual: true, crop: false, title: "Fiche d'un film → « Lecture » → le lecteur (chargement, lecture)", path: (i) => (i.film ? `/media/${i.film}` : null), repeat: 3, ms: 6000, wait: 1500,
    gesture: [{ click: { css: "button", text: ["Reprendre", "Lecture", "Lire"] } }],
    after: [{ key: "Escape", wait: 600 }, { key: "Escape", wait: 1500 }],
    probes: [{ name: "barre", css: ".animate-loading-bar" }],
    marks: [{ name: "route", js: "location.pathname.startsWith('/watch/')" }, { name: "chargement", js: visible(".animate-loading-bar") + " || " + visible("[aria-label='Retour']") }, { name: "lecture", js: "window.__rec.hits.chargement !== undefined && location.pathname.startsWith('/watch/') && !document.querySelector('.animate-loading-bar')" }] },
  { id: "instant-apercu", title: "Survol tenu d'une affiche (aperçus allumés) → la mini-carte → la vidéo qui joue", path: "/", keys: { tentacle_trailer_previews: "1" }, repeat: 3, ms: 6000,
    preAfterRest: [reveal()], gesture: [{ hover: poster() }],
    probes: [{ name: "minicarte", css: ".card-preview" }, { name: "surface", css: ".card-preview-surface" }, { name: "video", css: "video.card-preview-video" }],
    marks: [{ name: "minicarte", js: visible(".card-preview") + " && +getComputedStyle(document.querySelector('.card-preview-surface') ?? document.body).opacity > 0.95" }, { name: "demande", js: "performance.getEntriesByType('resource').some((e) => /trailers\\/(resolve|preview|prepare)/.test(e.name) && e.startTime > (window.__rec?.input ?? 1e12))" }, { name: "video", js: "[...document.querySelectorAll('video.card-preview-video')].some((v) => !v.paused && v.currentTime > 0 && v.readyState >= 2)" }] },

  // --- LES ANIMATIONS (D-1, D-16, D-17) ------------------------------------------------------------------------
  { id: "survol-affiche", title: "Survol d'une affiche de rangée : agrandissement, plateau", path: "/", ms: 900, preAfterRest: [reveal()], gesture: [{ hover: poster() }], probes: cardProbes() },
  { id: "survol-affiche-sortie", title: "Fin du survol d'une affiche", path: "/", ms: 700, preAfterRest: [reveal(), { hover: poster(), wait: 1100 }], gesture: [{ move: [700, 880] }], input: "mouseover", probes: cardProbes() },
  { id: "survol-vignette", title: "Survol d'une vignette 16:9 (« Là où vous en étiez »)", path: "/", ms: 900, preAfterRest: [reveal("Là où")], gesture: [{ hover: poster("Là où", 0) }], probes: cardProbes("Là où", 0) },
  { id: "rangee-fleche", title: "Rangée avancée par sa flèche (défilement)", path: "/", ms: 1200,
    preAfterRest: [reveal(), { hover: poster(), wait: 800 }],
    gesture: [{ click: { css: "section[aria-label^='Derniers ajouts — Films'] button[aria-label*=uivant], section[aria-label^='Derniers ajouts — Films'] button[aria-label*=droite]", index: 0 } }],
    probes: [{ name: "premiere", css: "section[aria-label^='Derniers ajouts — Films'] .media-tile", index: 0 }, { name: "sixieme", css: "section[aria-label^='Derniers ajouts — Films'] .media-tile", index: 5 }] },
  { id: "banniere-suivante", title: "Bannière de l'accueil : « Suivant » (fondu enchaîné)", path: "/", ms: 1800,
    gesture: [{ click: { css: `${hero} button`, label: "Suivant" } }],
    probes: [{ name: "fond0", css: `${hero} img`, index: 0 }, { name: "fond1", css: `${hero} img`, index: 1 }, { name: "fond2", css: `${hero} img`, index: 2 }, { name: "logo", css: `${hero} img[src*='Logo']` }] },
  { id: "banniere-repos", title: "Bannière de l'accueil au repos : travelling, rotation (8 s)", path: "/", ms: 8000,
    gesture: [{ move: [720, 160] }], input: "mouseover",
    probes: [{ name: "fond0", css: `${hero} img`, index: 0 }, { name: "fond1", css: `${hero} img`, index: 1 }] },
  { id: "pour-vous-banniere", title: "« Pour vous » : la bannière en tête (8 s)", path: "/recommendations", ms: 8000, wait: 1500,
    gesture: [{ move: [720, 160] }], input: "mouseover",
    probes: [{ name: "banniere", css: hero }, { name: "fond0", css: `${hero} img`, index: 0 }, { name: "fond1", css: `${hero} img`, index: 1 }] },
  { id: "pour-vous-alternative", title: "« Pour vous » (MAQUETTE, REF_RECO_SPOTLIGHT=1) : clic sur une alternative « Ou bien » (fondu enchaîné)", path: "/recommendations", ms: 1800, wait: 1500,
    gesture: [{ click: { css: "button", text: "Sherlock Junior" } }],
    probes: [{ name: "fond0", css: "section[aria-label] img", index: 0 }, { name: "fond1", css: "section[aria-label] img", index: 1 }, { name: "titre", css: "h1, h2", index: 0 }] },
  { id: "menu-compte", title: "Menu du compte : ouverture", path: "/", ms: 600, gesture: [{ click: { label: "Paramètres du compte" } }], probes: [{ name: "menu", css: "[role=menu]" }] },
  { id: "menu-compte-fermeture", title: "Menu du compte : fermeture (Échap)", path: "/", ms: 600, preAfterRest: [{ click: { label: "Paramètres du compte" }, wait: 800 }], gesture: [{ key: "Escape" }], probes: [{ name: "menu", css: "[role=menu]" }] },
  { id: "menu-plus", title: "Menu « Plus » : ouverture", path: "/", ms: 600, gesture: [{ click: { css: "button[aria-haspopup=dialog]", text: "Plus" } }], probes: [{ name: "panneau", css: "[role=dialog]" }] },
  { id: "notifications", title: "Panneau des notifications : ouverture", path: "/", ms: 600, gesture: [{ click: { css: "button[aria-label^=Notifications]" } }], probes: [{ name: "panneau", css: "[role=dialog]" }] },
  { id: "palette", title: "Palette ⌘K : ouverture", path: "/", ms: 600, gesture: [{ key: "k", meta: true }], probes: [{ name: "palette", css: "[role=dialog]" }] },
  { id: "palette-fermeture", title: "Palette ⌘K : fermeture (Échap)", path: "/", ms: 600, preAfterRest: [{ key: "k", meta: true, wait: 900 }], gesture: [{ key: "Escape" }], probes: [{ name: "palette", css: "[role=dialog]" }] },
  { id: "menu-tri", title: "Bibliothèque : menu de tri", path: (i) => (i.libFilms ? `/library/${i.libFilms}` : null), ms: 600, gesture: [{ click: { css: "button[aria-haspopup]", text: "Titre" } }], probes: [{ name: "menu", css: "[role=menu], [role=listbox]" }] },
  { id: "modale-garder-hors-ligne", title: "Fiche : modale « garder hors ligne »", path: (i) => (i.film ? `/media/${i.film}` : null), wait: 1500, ms: 800,
    gesture: [{ click: { label: "Télécharger" } }], after: [{ key: "Escape", wait: 600 }], probes: [{ name: "modale", css: "[role=dialog]" }] },
  { id: "fiche-saisons-fleche", title: "Fiche d'une série (MAQUETTE, REF_MANY_SEASONS=1 : 12 saisons) : flèche droite du carrousel des saisons (D-10)", path: (i) => (i.serie ? `/media/${i.serie}` : null), wait: 1500, ms: 1200,
    preAfterRest: [{ eval: "(document.querySelector('[role=tablist][data-season-tabs]')?.scrollIntoView({ block: 'center' }), true)", wait: 900 }, { hover: "[role=tablist][data-season-tabs]", wait: 900 }],
    gesture: [{ click: { css: "div:has(> [data-season-tabs]) .hover-reveal button", index: 0 } }],
    probes: [{ name: "onglets", css: "[role=tablist][data-season-tabs]" }, { name: "onglet0", css: "[data-season-tabs] [role=tab]", index: 0 }, { name: "onglet8", css: "[data-season-tabs] [role=tab]", index: 8 }, { name: "fleches", css: "div:has(> [data-season-tabs]) .hover-reveal" }] },
  { id: "trickplay-serveur", title: "D-19 : lecteur d'un épisode à trickplay, la barre survolée → les vignettes (requêtes relevées, expurgées)",
    path: (i) => (i.trickplayEpisode ? `/watch/${i.trickplayEpisode}` : null), wait: 6000, ms: 2500, network: "Trickplay|trickplay",
    preAfterRest: [{ move: [720, 450], wait: 600 }],
    gesture: [{ hover: ".pl-seek, .lgp-scrub__zone", dx: -200 }], input: "mouseover",
    after: [{ key: "Escape", wait: 800 }, { key: "Escape", wait: 1500 }],
    probes: [{ name: "vignette", css: "[class*=trickplay], [class*=thumbnail], [class*=preview] img" }] },
  { id: "octave-bascule", title: "Bascule Tentacle → Octave (l'interrupteur « Mode musique » de la barre)", path: "/", ms: 1800, wait: 1200,
    gesture: [{ click: { css: "button[role=switch][aria-label='Mode musique']" } }], after: [{ eval: "(history.pushState({}, '', '/'), dispatchEvent(new PopStateEvent('popstate')), true)", wait: 1500 }],
    probes: [{ name: "interrupteur", css: "button[role=switch][aria-label='Mode musique']" }, { name: "racine", css: "#root" }] },
  { id: "octave-survol-album", title: "Octave : survol d'une carte d'album", path: "/octave", ms: 900, wait: 1500,
    gesture: [{ hover: { css: "a[href*='/octave/album/']", index: 0 } }], probes: [{ name: "album", css: "a[href*='/octave/album/']", index: 0 }, { name: "image", css: "a[href*='/octave/album/'] img", index: 0 }] },
  { id: "octave-survol-piste", title: "Octave : survol d'une ligne de titre (album)", path: (i) => (i.album ? `/octave/album/${i.album}` : null), ms: 700, wait: 1500,
    gesture: [{ hover: { css: "[role=row], li", index: 1 } }], probes: [{ name: "ligne", css: "[role=row], li", index: 1 }] },
  { id: "lecteur-commandes", title: "Lecteur : les commandes reparaissent au mouvement du pointeur (après masquage)", path: (i) => (i.film ? `/watch/${i.film}` : null), wait: 7000, ms: 1200,
    preAfterRest: [{ move: [720, 450], wait: 300 }, { move: [1, 899], wait: 4500 }],
    gesture: [{ move: [720, 500] }], input: "mouseover", after: [{ key: "Escape", wait: 600 }, { key: "Escape", wait: 1500 }],
    probes: [{ name: "barre", css: ".pl-seek, .lgp-scrub__zone" }, { name: "retour", css: "button[aria-label='Retour']" }] },
  { id: "nouvelle-invitation", title: "Administration : modale « Nouvelle invitation »", account: "Knaoxadmin", keys: { tentacle_profile_launch_stay: adminStay }, path: "/admin/invites", ms: 800,
    gesture: [{ click: { css: "button", text: "Nouvelle invitation" } }], probes: [{ name: "modale", css: "[role=dialog]" }] },
];
