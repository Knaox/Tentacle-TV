// Lot « reglages » et « pages » (propriétaire : `comptes`) — les rubriques des réglages (web large), À propos,
// crédits, aide, jumelage, support ; compte de test ordinaire. Les adresses d'avant (`/settings/data`…) sont
// déjà arpentées (voir le rapport) : seules les adresses FINALES sont capturées.
const zone = "comptes";
const owner = "comptes";
const r = (id, path, title, extra = {}) => ({ id, zone, owner, title, path, ...extra });
const search = (q) => ({ name: `recherche-${q}`, title: `Recherche des réglages « ${q} »`, steps: [{ click: "input[type=search], nav input, aside input, input[placeholder*=echerch]" }, { type: q, wait: 900 }], reload: true });

export const reglages = [
  r("reglages-lecture", "/settings/playback", "Réglages › Regarder › Lecture", {
    states: [search("sous"), { name: "survol-rubrique", title: "Une rubrique du rail survolée", steps: [{ hover: { css: "a, button", text: "Apparence" }, wait: 700 }] },
      { name: "survol-interrupteur", title: "Un interrupteur survolé", steps: [{ hover: { css: "[role=switch]", index: 0 }, wait: 700 }] }] }),
  r("reglages-langues", "/settings/languages", "Réglages › Regarder › Langues et sous-titres"),
  r("reglages-telechargements", "/settings/downloads", "Réglages › Regarder › Téléchargements (droit coupé au banc : redirigé)"),
  r("reglages-apparence", "/settings/appearance", "Réglages › Interface › Apparence (thème, Liquid Glass, délai des aperçus)"),
  r("reglages-personnalisation", "/settings/personalization", "Réglages › Interface › Accueil et découverte"),
  r("reglages-famille", "/settings/family", "Réglages › Vous › Famille (compte sans famille : redirigé)"),
  r("reglages-securite", "/settings/security", "Réglages › Vous › Compte et sécurité"),
];

export const pages = [
  r("a-propos", "/about", "À propos"),
  r("credits", "/credits", "Crédits"),
  r("aide-bandes-annonces", "/help/trailers", "Aide — bandes-annonces"),
  r("jumelage", "/pair-device", "Jumeler un appareil"),
  r("support-compte", "/support", "Support (compte ordinaire)"),
];
