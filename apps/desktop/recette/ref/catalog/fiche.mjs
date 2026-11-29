// Lot « fiche » (propriétaire : `fiche`) — fiche film et série (saisons, épisodes), épisode, collection, personne,
// hors ligne des films (`/downloads`, « Sur cet appareil »).
const zone = "fiche";
const owner = "fiche";
const media = (key) => (i) => (i[key] ? `/media/${i[key]}` : null);
const label = (l) => ({ label: l });
const text = (t, css = "button") => ({ css, text: t });
const closeDialog = [{ key: "Escape", wait: 500 }];

const actions = [
  { name: "survol-lecture", title: "« Lecture » (ou « Reprendre ») survolé", steps: [{ hover: { css: "button[aria-label^='Lecture'], button[aria-label^='Reprendre']" }, wait: 700 }] },
  { name: "survol-bande-annonce", title: "« Bande-annonce » survolé", steps: [{ hover: label("Regarder la bande-annonce"), wait: 700 }] },
  { name: "survol-ma-liste", title: "Rond « Ajouter à ma liste » survolé", steps: [{ hover: label("Ajouter à ma liste"), wait: 1000 }] },
  { name: "survol-note", title: "Étoiles survolées (7 sur 10)", steps: [{ hover: label("Noter 7 sur 10"), wait: 700 }] },
  // ⚠️ Le clic CRÉE un groupe Watch Together (l'appareil en devient l'hôte) : l'état le QUITTE aussitôt, sinon
  // toutes les pages suivantes portent la bulle du chat et le bouton actif.
  { name: "regarder-ensemble", title: "« Regarder ensemble » : le groupe créé (« Votre groupe est prêt »)", steps: [{ click: label("Regarder ensemble"), wait: 1300 }],
    after: [{ click: { css: "[role=dialog] button", text: "Quitter le groupe" }, wait: 900 }, { click: { css: "[role=dialog] button, [role=alertdialog] button", text: "Quitter" }, wait: 700 }, { key: "Escape", wait: 400 }] },
  { name: "affiche-agrandie", title: "Affiche agrandie", steps: [{ click: label("Agrandir l'affiche"), wait: 1000 }], after: closeDialog },
  { name: "survol-retour", title: "« Retour » survolé", steps: [{ hover: text("Retour", "button, a"), wait: 700 }] },
];

export const fiche = [
  { id: "film", zone, owner, title: "Fiche d'un film (Metropolis : logo, bande-annonce, casting, infos techniques)", path: media("film"),
    shortcuts: ["Échap : fermer une modale ; « Retour » : la page d'avant"],
    states: [
      ...actions,
      { name: "garder-hors-ligne", title: "Modale « garder hors ligne » (bouton Télécharger)", steps: [{ click: label("Télécharger"), wait: 1300 }], frames: [100, 300, 600], after: closeDialog },
      { name: "voir-plus", title: "Résumé déplié (« Voir plus »)", steps: [{ click: text("Voir plus"), wait: 800 }], reload: true },
      { name: "bande-annonce", title: "Lecteur de bande-annonce ouvert", steps: [{ click: label("Regarder la bande-annonce"), wait: 3500 }], after: closeDialog, reload: true },
      { name: "infos-techniques", title: "« Infos techniques » dépliées", steps: [{ click: text("Infos techniques"), wait: 900 }], reload: true },
      { name: "casting-survol", title: "Une personne du casting survolée (cœur, flèches de la rangée)", steps: [{ hover: { css: "a[href^='/person/']", index: 1 }, wait: 900 }] },
      { name: "extra-survol", title: "Une bande-annonce de la rangée survolée", steps: [{ hover: { css: "button[class*='group/extra']", index: 0 }, wait: 900 }] },
      { name: "defilee-400", title: "Fiche défilée de 400 pt (l'en-tête qui se fond)", steps: [{ scroll: 400, wait: 800 }] },
    ] },
  { id: "film-banc", zone, owner, title: "Fiche d'un film sans logo ni casting (film du banc)", path: media("filmBanc") },
  { id: "film-charge", zone, owner, title: "Fiche d'un film dans Ma liste et en favori (Charge) : ronds actifs", path: media("filmCharge") },
  { id: "serie", zone, owner, title: "Fiche d'une série (Breaking Bad : saisons, épisodes, bonus)", path: media("serie"),
    states: [
      ...actions.slice(0, 4), // sans « Regarder ensemble »
      { name: "saison-1", title: "Onglet « Season 1 »", steps: [{ click: { css: "[role=tab]", text: "Season 1" }, wait: 1200 }] },
      { name: "specials", title: "Onglet « Specials »", steps: [{ click: { css: "[role=tab]", text: "Specials" }, wait: 1200 }] },
      { name: "episode-survol", title: "Un épisode survolé", steps: [{ hover: { css: "[role=button]", index: 0 }, wait: 900 }] },
      { name: "selection", title: "Mode « Sélectionner » des épisodes", steps: [{ click: text("Sélectionner"), wait: 900 }], reload: true },
      { name: "garder-saison", title: "« Télécharger la saison » (modale)", steps: [{ click: text("Télécharger la saison"), wait: 1300 }], after: closeDialog },
      { name: "garder-serie", title: "« Télécharger la série » (modale)", steps: [{ click: label("Télécharger la série"), wait: 1300 }], after: closeDialog },
      { name: "bonus-survol", title: "Un bonus survolé", steps: [{ hover: { css: "button[class*='group/extra']", index: 1 }, wait: 900 }] },
    ] },
  { id: "serie-saison-adresse", zone, owner, title: "Fiche d'une série ouverte sur une saison (`?season=`)", path: (i) => (i.serie && i.season ? `/media/${i.serie}?season=${i.season}` : null) },
  { id: "serie-bebop", zone, owner, title: "Fiche d'une autre série (Cowboy Bebop : deux versions d'un épisode)", path: media("serieBebop") },
  { id: "saison", zone, owner, title: "Fiche d'une saison", path: media("season") },
  { id: "episode", zone, owner, title: "Fiche d'un épisode", path: media("episode"), states: actions.slice(0, 3) },
  { id: "collection", zone, owner, title: "Fiche d'une collection (« Voir les 3 titres »)", path: media("boxset"),
    states: [{ name: "titres", title: "« Voir les 3 titres »", steps: [{ click: text("Voir les"), wait: 1200 }] }] },
  { id: "personne", zone, owner, title: "Page d'une personne (Gustav Fröhlich)", path: (i) => (i.person ? `/person/${i.person}` : null),
    states: [
      { name: "survol-coeur", title: "Cœur « Aimer » survolé", steps: [{ hover: { css: "button[aria-label^='Aimer']" }, wait: 900 }] },
      { name: "survol-affiche", title: "Un titre de la filmographie survolé", steps: [{ hover: { css: ".media-tile", index: 0 }, wait: 1100 }] },
    ] },
  { id: "fiche-introuvable", zone, owner, title: "Fiche d'un titre qui n'existe pas (erreur)", path: "/media/00000000000000000000000000000000", wait: 2500 },
  { id: "hors-ligne", zone, owner, title: "Téléchargements (hors ligne des films) — vide", path: "/downloads",
    notes: "Aucun titre gardé au banc (profil jetable) : seule la page VIDE est en référence ; la liste remplie, la file et les fiches hors ligne (`/offline/item`, `/offline/series`) manquent.",
    states: [
      { name: "survol-parcourir", title: "« Parcourir la bibliothèque » survolé", steps: [{ hover: text("Parcourir la bibliothèque", "button, a"), wait: 700 }] },
      { name: "survol-mode", title: "Interrupteur « Mode hors ligne » survolé (jamais basculé)", steps: [{ hover: "[role=switch]:not([aria-label='Mode musique'])", wait: 700 }] },
    ] },
  { id: "sur-cet-appareil", zone, owner, title: "« Sur cet appareil » (catalogue local) — vide", path: "/on-device" },
];
