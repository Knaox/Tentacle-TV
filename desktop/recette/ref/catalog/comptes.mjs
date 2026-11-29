// Lot « connexion et profils » (propriétaire : `comptes`) — connexion, inscription, « Qui regarde ? », jumelage.
const zone = "comptes";
const owner = "comptes";
const out = "aucun";
const sansVerre = ["sombre-sans-verre", "clair-sans-verre"];

export const connexion = [
  { id: "connexion", zone, owner, account: out, title: "Connexion (serveur déjà choisi)", path: "/login", tiles: false,
    notes: "Entrée dans un champ = UN envoi. « Changer de serveur » ramène à l'écran « Bienvenue ».",
    states: [
      { name: "focus-utilisateur", title: "Champ « Nom d'utilisateur » au focus", steps: [{ click: "input[type=text], input[autocomplete=username], input:not([type=password])" }] },
      { name: "saisie", title: "Champs remplis (mot de passe masqué) : le bouton s'allume", steps: [{ click: "input:not([type=password])" }, { type: "Knaoxtest" }, { click: "input[type=password]" }, { type: "motdepasse" }], reload: true },
      { name: "mot-de-passe-visible", title: "Mot de passe affiché (l'œil)", steps: [{ click: "input[type=password]" }, { type: "motdepasse" }, { click: { css: "form button[type=button]", index: 0 } }], reload: true },
      { name: "survol-bouton", title: "« Se connecter » survolé (champs remplis)", steps: [{ click: "input:not([type=password])" }, { type: "Knaoxtest" }, { click: "input[type=password]" }, { type: "motdepasse" }, { hover: { css: "button", text: "Se connecter" } }], reload: true },
      { name: "erreur-identifiants", title: "Mauvais mot de passe : l'alerte", variants: sansVerre, steps: [{ click: "input:not([type=password])" }, { type: "Knaoxtest" }, { click: "input[type=password]" }, { type: "mauvais-mot-de-passe" }, { key: "Enter", wait: 3500 }], reload: true },
      { name: "mot-de-passe-oublie", title: "« Mot de passe oublié ? »", steps: [{ click: { css: "a, button", text: "Mot de passe oublié" }, wait: 900 }], reload: true },
      { name: "langue-en", title: "Interface en anglais (bascule FR / EN)", steps: [{ click: { css: "button", text: "EN" }, wait: 900 }], after: [{ click: { css: "button", text: "FR" }, wait: 600 }] },
    ] },
  { id: "inscription", zone, owner, account: out, title: "Créer un compte (clé d'invitation)", path: "/register", tiles: false,
    states: [
      { name: "saisie", title: "Champs remplis", steps: [{ click: { css: "input", index: 0 } }, { type: "ABCD-1234" }, { click: { css: "input", index: 1 } }, { type: "Nouveau" }, { click: { css: "input", index: 2 } }, { type: "motdepasse1" }, { click: { css: "input", index: 3 } }, { type: "motdepasse1" }] },
      { name: "erreur-cle", title: "Clé d'invitation inventée : l'alerte", variants: sansVerre, steps: [{ click: { css: "input", index: 0 } }, { type: "ABCD-1234" }, { click: { css: "input", index: 1 } }, { type: "Nouveau" }, { click: { css: "input", index: 2 } }, { type: "motdepasse1" }, { click: { css: "input", index: 3 } }, { type: "motdepasse1" }, { key: "Enter", wait: 3000 }], reload: true },
      { name: "mots-de-passe-differents", title: "Confirmation différente", steps: [{ click: { css: "input", index: 2 } }, { type: "motdepasse1" }, { click: { css: "input", index: 3 } }, { type: "autre" }, { key: "Tab", wait: 500 }], reload: true },
    ] },
  { id: "inscription-invitation", zone, owner, account: out, title: "Créer un compte, clé préremplie par le lien d'invitation", path: "/register?invite=ABCD-1234", tiles: false },
];

// L'écran « Bienvenue » : aucune adresse posée (lancement `--no-server-url`).
export const bienvenue = [
  { id: "bienvenue", zone, owner, account: out, title: "Bienvenue — l'adresse du serveur (premier lancement, « Changer de serveur »)", path: "/", stay: true, tiles: false,
    notes: "La référence CEF n'a PAS de mode direct : une adresse de Jellyfin y est REFUSÉE (« pas un serveur Tentacle »). Le mode direct du bureau GPUI se juge donc sur ces mêmes écrans, avec ce que Jellyfin seul sait faire.",
    states: [
      { name: "saisie", title: "Adresse saisie : le bouton s'allume", steps: [{ click: "input" }, { key: "a", meta: true, wait: 150 }, { type: "tentacle.exemple.fr" }] },
      { name: "erreur-injoignable", title: "Adresse injoignable : l'alerte", steps: [{ click: "input" }, { key: "a", meta: true, wait: 150 }, { type: "http://127.0.0.1:9" }, { key: "Enter", wait: 6000 }], reload: true },
      { name: "erreur-jellyfin", title: "Une adresse de Jellyfin : refusée (pas de mode direct dans la référence)", steps: [{ click: "input" }, { key: "a", meta: true, wait: 150 }, { type: "http://127.0.0.1:5449" }, { key: "Enter", wait: 6000 }], reload: true },
      { name: "verification", title: "Pendant la vérification (bouton en attente)", steps: [{ click: "input" }, { key: "a", meta: true, wait: 150 }, { type: "http://10.255.255.1" }, { key: "Enter", wait: 600 }], reload: true },
    ] },
];

// « Qui regarde ? » : Knaoxadmin (propriétaire d'une famille avec un invité), sans profil retenu.
export const profils = [
  { id: "qui-regarde", zone, owner, account: "Knaoxadmin", title: "« Qui regarde ? » à l'ouverture (propriétaire + invité)", path: "/", stay: true, keepDialogs: true, tiles: false,
    states: [
      { name: "survol-profil", title: "Un profil survolé", steps: [{ hover: { css: "main button, [role=dialog] button, button", index: 0 }, wait: 700 }], keep: true },
      { name: "survol-invite", title: "Le profil de l'invité survolé", steps: [{ hover: { css: "button", index: 1 }, wait: 700 }], keep: true },
      { name: "code-pin", title: "Le pavé du code PIN (profil protégé)", steps: [{ click: { css: "button", index: 0 }, wait: 1200 }], keep: true },
      { name: "code-pin-saisie", title: "Trois chiffres saisis", steps: [{ key: "1", wait: 200 }, { key: "2", wait: 200 }, { key: "3", wait: 500 }], keep: true },
    ] },
];
