// Lot « coquille » (propriétaire : `socle`) — bande de titre, barre du haut, menus, nouveautés, introuvable.
const zone = "coquille";
const owner = "socle";
const account = { label: "Paramètres du compte" };

export const coquille = [
  { id: "nouveautes", zone, owner, title: "Modale des nouveautés (premier lancement)", path: "/", stay: true, keepDialogs: true,
    notes: "S'ouvre seule au premier lancement d'une version ; Échap ou « Fermer » la referme.",
    states: [
      { name: "page-2", title: "Deuxième nouveauté (« Suivant »)", steps: [{ click: { css: "[role=dialog] button", text: "Suivant" } }], keep: true },
      { name: "survol-entree", title: "Survol d'une entrée de la liste", steps: [{ hover: { css: "[role=dialog] button", text: "Nouveau « Qui regarde" } }], keep: true },
    ],
    post: [{ click: { css: "[role=dialog] button", label: "Fermer" }, wait: 3000 }] },
  { id: "galerie-invitation", zone: "comptes", owner: "comptes", title: "Invitation de la galerie des photos de profil (après les nouveautés, compte sans photo)", path: "/", stay: true, keepDialogs: true,
    notes: "S'ouvre UNE fois par compte et par appareil, après la porte des nouveautés ; « Pas maintenant » la referme.",
    states: [
      { name: "survol-personnage", title: "Survol d'un personnage (son tempérament)", steps: [{ hover: { css: "[role=dialog] button img, [role=dialog] [role=option], [role=dialog] button[aria-pressed]", index: 2 }, wait: 900 }], keep: true },
      { name: "personnage-choisi", title: "Un personnage désigné (« Choisir » s'allume)", steps: [{ click: { css: "[role=dialog] button img, [role=dialog] [role=option], [role=dialog] button[aria-pressed]", index: 2 }, wait: 900 }], keep: true },
      { name: "defilee", title: "Galerie défilée (collections suivantes)", steps: [{ wheel: 600, at: [720, 500], wait: 900 }], keep: true },
    ],
    post: [{ click: { css: "[role=dialog] button", text: "Pas maintenant" }, wait: 800 }] },
  { id: "barre-du-haut", zone, owner, title: "Barre du haut et bande de titre (sur l'accueil)", path: "/",
    shortcuts: ["⌘K ou « / » : ouvrir la recherche (palette)", "Échap : fermer un menu, la palette, une modale"],
    states: [
      { name: "menu-compte", title: "Menu du compte ouvert", steps: [{ click: account }] },
      { name: "menu-compte-survol", title: "Menu du compte, une ligne survolée", steps: [{ click: account }, { hover: { css: "[role=menu] [role=menuitem], [role=menu] a, [role=menu] button", index: 1 } }] },
      { name: "menu-plus", title: "Menu « Plus » ouvert", steps: [{ click: { css: "button[aria-haspopup=dialog]", text: "Plus" } }] },
      { name: "notifications", title: "Panneau des notifications", steps: [{ click: { label: "Notifications" } }] },
      { name: "watch-together", title: "Panneau Watch Together", steps: [{ click: { label: "Watch Together" } }] },
      { name: "palette", title: "Palette de recherche (⌘K), vide", steps: [{ key: "k", meta: true, wait: 700 }] },
      { name: "palette-saisie", title: "Palette de recherche, « metro » saisi", steps: [{ key: "k", meta: true, wait: 600 }, { type: "metro", wait: 1800 }] },
      { name: "palette-barre", title: "Palette ouverte par la barre (clic sur le champ)", steps: [{ click: { label: "Ouvrir la recherche" }, wait: 700 }] },
      { name: "survol-onglet", title: "Survol d'un onglet de la barre", steps: [{ hover: { css: "header a, nav a", text: "Films" } }] },
      { name: "survol-recherche", title: "Survol du champ de recherche", steps: [{ hover: { label: "Ouvrir la recherche" } }] },
      { name: "survol-mode-musique", title: "Survol de la bascule « Mode musique »", steps: [{ hover: { label: "Mode musique" }, wait: 1200 }] },
      { name: "survol-telechargements", title: "Survol du bouton Téléchargements", steps: [{ hover: { label: "Téléchargements" }, wait: 1200 }] },
      { name: "survol-avatar", title: "Survol de l'avatar", steps: [{ hover: account }] },
      { name: "focus-clavier", title: "Focus clavier (Tab ×3) : l'anneau de focus", steps: [{ key: "Tab" }, { key: "Tab" }, { key: "Tab" }] },
      { name: "defilee-120", title: "Barre au défilement (120 pt)", steps: [{ scroll: 120, wait: 900 }] },
      { name: "defilee-900", title: "Barre au défilement (900 pt)", steps: [{ scroll: 900, wait: 900 }] },
    ] },
  { id: "introuvable", zone, owner, title: "Page introuvable", path: "/cette-page-n-existe-pas" },
  { id: "barre-bibliotheque", zone, owner, title: "Barre du haut, un onglet de bibliothèque actif", path: (ids) => (ids.libFilms ? `/library/${ids.libFilms}` : null),
    states: [{ name: "defilee-600", title: "Barre au défilement (600 pt)", steps: [{ scroll: 600, wait: 900 }] }] },
  { id: "barre-reglages", zone, owner, title: "Barre du haut hors des onglets (réglages)", path: "/settings" },
];
