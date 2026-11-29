// Lot « admin » (propriétaire : `ensemble`) — administration, tickets, statistiques, compte ADMINISTRATEUR du banc.
// Demande de `ensemble` (16/11) : vue d'ensemble, comptes (+ fiche d'un compte), Famille, séances, invitations
// (+ modale), tickets, services, accès à distance, système, métadonnées, extensions, transferts, support, stats.
const zone = "ensemble";
const owner = "ensemble";
const account = "Knaoxadmin";
const text = (t, css = "button") => ({ css, text: t });
// Le compte administrateur est propriétaire d'une famille : sans cette clé, « Qui regarde ? » s'ouvre au lancement.
const stay = (s) => JSON.stringify({ server: "http://127.0.0.1:13001", accountId: s.user.Id, profileId: s.user.Id, hasPin: true });
const r = (id, path, title, extra = {}) => ({ id, zone, owner, account, title, path, ...extra });

export const admin = [
  r("admin", "/admin", "Administration — vue d'ensemble (« À régler », « Recommandations », carte « Serveur Tentacle »)", {
    keys: { tentacle_profile_launch_stay: stay }, reload: "/", dismissAll: true,
    states: [
      { name: "survol-carte", title: "Une entrée survolée", steps: [{ hover: { css: "a.lg-content, button.lg-content", index: 0 }, wait: 700 }] },
      { name: "rail-survol", title: "Une entrée du rail survolée", steps: [{ hover: { css: "button.lgc-sidebar-item", index: 1 }, wait: 700 }] },
      { name: "notifications", title: "Panneau des notifications REMPLI (2 non lues chez l'administrateur)", steps: [{ click: { css: "button[aria-label^=Notifications]" }, wait: 900 }] },
      { name: "watch-together", title: "Panneau Watch Together (administrateur)", steps: [{ click: { label: "Watch Together" }, wait: 900 }] },
    ] }),
  r("admin-users", "/admin/users", "Administration — comptes", {
    states: [
      { name: "fiche-compte", title: "La fiche d'un compte ouverte", steps: [{ click: { css: "button.lg-content-tile", index: 0 }, wait: 1200 }] },
      { name: "survol-ligne", title: "Une ligne survolée", steps: [{ hover: { css: "button.lg-content-tile", index: 1 }, wait: 700 }] },
    ] }),
  r("admin-sessions", "/admin/sessions", "Administration — séances en cours"),
  r("admin-services", "/admin/services", "Administration — services"),
  r("admin-family", "/admin/family", "Administration — Famille"),
  r("admin-invites", "/admin/invites", "Administration — invitations", {
    states: [{ name: "nouvelle-invitation", title: "Modale « Nouvelle invitation »", steps: [{ click: text("Nouvelle invitation"), wait: 900 }] }] }),
  r("admin-tickets", "/admin/tickets", "Administration — tickets"),
  r("admin-remote-access", "/admin/remote-access", "Administration — accès à distance"),
  r("admin-system", "/admin/system", "Administration — système"),
  r("admin-metadata", "/admin/metadata", "Administration — métadonnées"),
  r("admin-plugins", "/admin/plugins", "Administration — extensions", {
    states: [{ name: "onglet-sources", title: "Onglet « Sources »", steps: [{ click: { css: "button, a, [role=tab]", text: "Sources" }, wait: 900 }] }] }),
  r("admin-downloads", "/admin/downloads", "Administration — transferts"),
  r("support", "/support", "Support — tickets du compte", {
    states: [{ name: "nouveau-ticket", title: "Feuille « Nouveau ticket »", steps: [{ click: text("Nouveau ticket"), wait: 900 }] }] }),
  r("stats", "/stats", "Statistiques"),
];
