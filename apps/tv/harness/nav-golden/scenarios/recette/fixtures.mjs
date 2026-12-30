/** Recette de la Mue (30/12) : la rangée filtrée porte un titre LONG, sa pastille sort de l'aplomb de la première carte. */
function longTitle(data) {
  data.route("GET", /^\/api\/preferences\/home-layout$/, (req, res, { json }) => {
    const rows = ["resume", "nextUp", "reco:inLibrary", "watched"].map((key) => ({ key, enabled: true }));
    json(res, 200, { stored: true, layout: { heroMode: "resume", heroFixedItemId: null, rows, cardDensity: "normal" }, catalog: rows });
  });
}
/** Un serveur qui jumelle par code à quatre signes : le code est servi, personne ne le valide. */
function serverCode(data) {
  data.route("POST", /^\/api\/pair\/device/, (req, res, { json }) => json(res, 200, { code: "K7P4", expiresAt: new Date(Date.now() + 300_000).toISOString() }));
  data.route("GET", /^\/api\/pair\/device/, (req, res, { json }) => json(res, 200, { status: "pending" }));
}

/** Un serveur qui fait la connexion rapide : six chiffres et un QR code, en attente du téléphone. */
function quickCode(data) {
  data.route("GET", /^\/api\/config$/, (req, res, { json }) => json(res, 200, { capabilities: ["account.quickConnect"], features: { quickConnect: { enabled: true } } }));
  data.route("POST", /^\/api\/quick-connect\/initiate$/, (req, res, { json }) => json(res, 200, { code: "482913", expiresIn: 300, interval: 2, serverId: "banc" }));
  data.route("POST", /^\/api\/quick-connect\/claim$/, (req, res, { json }) => json(res, 200, { status: "pending", interval: 2 }));
}

/** Un serveur qui laisse changer la photo depuis la TV. */
function photos(data) {
  data.route("GET", /^\/api\/config$/, (req, res, { json }) => json(res, 200, { capabilities: ["avatars.devicePhoto"] }));
  data.route("GET", /^\/api\/avatars\/device-photo$/, (req, res, { json }) => json(res, 200, { allowed: true }));
}

/** Rien à regarder : aucune reprise, aucun ajout, aucune liste, aucune bibliothèque remplie. */
function nothing(data) {
  for (const list of ["resume", "nextUp", "latest", "watched", "watchlist", "favorites"]) data.setList(list, []);
  data.setLibraries([{ id: "00000000000000000000000000000001", name: "Vide", collectionType: "movies", items: [] }]);
  emptyReco(data);
}
function emptyReco(data) {
  data.route("GET", /^\/api\/reco\/page$/, (req, res, { json }) => json(res, 200, { state: "ready", generating: false, rows: [] }));
}

const NONE = { maxParentalRating: null, maxParentalSubRating: null, blockUnratedItems: [], blockedTags: [], accessSchedules: [] };
const PARENTAL = { parental: NONE, parentalCeiling: { ...NONE, allowedTags: [] } };
const member = (userId, kind, name, color, patch = {}) => ({
  userId, kind, name, color, hasPin: false, imageTag: null, since: "2026-10-01T12:00:00.000Z", createdBy: kind === "guest" ? "banc-user" : null,
  createdByName: kind === "guest" ? "Knaoxtest" : null, rights: kind === "guest" ? null : { createGuests: true }, guestRights: kind === "guest" ? { requestTitles: false } : null, ...patch,
});

/** La famille ENTIÈRE, gérée depuis la TV : le propriétaire, un membre, deux invités, une invitation en attente. */
function managedFamily(data) {
  const profiles = [member("banc-user", "owner", "Knaoxtest", "violet", { hasPin: true }), member("banc-guest", "guest", "Léa", "teal", PARENTAL),
    member("banc-tom", "guest", "Tom", "amber", PARENTAL), member("banc-membre", "member", "Camille", "rose", PARENTAL)];
  const rights = { manageMembers: true, createGuests: true, manageGuests: "all", manageRoles: true, manageMinors: true };
  const pendingInvitations = [{ id: "inv-1", inviteeUserId: "banc-alex", inviteeName: "Alex", createdAt: "2026-12-01T12:00:00.000Z", expiresAt: "2027-12-01T12:00:00.000Z" }];
  data.route("GET", /^\/api\/config$/, (req, res, { json }) => json(res, 200, {
    capabilities: ["family.roles", "family.parentalControls", "family.memberParental"],
    features: { family: { v: 2, enabled: true, guests: true, guestRequests: true } },
  }));
  data.route("GET", /^\/api\/family$/, (req, res, { json }) => json(res, 200, {
    v: 2, switches: { families: true, guests: true }, limits: { maxProfiles: 8, maxGuests: 5 }, owned: null, memberships: [], incoming: [],
    account: { canOwn: true, canJoin: false, reviewAccount: false, hasPin: true, personalSession: false, managing: true },
    family: { id: "famille", role: "owner", owner: { userId: "banc-user", name: "Knaoxtest" }, profiles, pendingInvitations, rights, createdAt: "2026-10-01T12:00:00.000Z", since: null },
  }));
  data.route("GET", /^\/api\/family\/candidates$/, (req, res, { json }) => json(res, 200, [
    { userId: "banc-alex", name: "Alex", imageTag: null, status: "invited" }, { userId: "banc-sam", name: "Sam", imageTag: null, status: "available" }, { userId: "banc-noe", name: "Noé", imageTag: null, status: "available" }]));
  data.route("GET", /^\/api\/family\/parental\/options$/, (req, res, { json }) => json(res, 200, {
    parentalRatings: [{ name: "Tous publics", score: 0, subScore: null }, { name: "10", score: 10, subScore: null }, { name: "12", score: 12, subScore: null }, { name: "16", score: 16, subScore: null }, { name: "18", score: 18, subScore: null }], unratedItemTypes: ["Movie", "Series"], knownTags: [] }));
}

export default {
  "famille-geree": { description: "la famille entière, gérée depuis la TV : un membre, deux invités, une invitation", apply: managedFamily },
  "tout-lent": { description: "chaque réponse prend 14 s, santé et configuration exceptées", apply: (data) => { data.modes.slowMs = "14000"; } },
  "un-peu-lent": { description: "chaque réponse prend 4 s : la page attend, puis arrive", apply: (data) => { data.modes.slowMs = "4000"; } },
  "tout-casse": { description: "chaque réponse est un 500, santé et configuration exceptées", apply: (data) => { data.modes.pages = "broken"; } },
  "listes-vides": { description: "Ma liste et Mes favoris vides", apply: (data) => { data.setList("watchlist", []); data.setList("favorites", []); } },
  "bibliotheque-vide": { description: "une bibliothèque de films sans aucun film", apply: (data) => data.setLibraries([{ id: "00000000000000000000000000000001", name: "Vide", collectionType: "movies", items: [] }]) },
  "reco-vide": { description: "« Pour vous » n'a rien à proposer", apply: emptyReco },
  "tout-vide": { description: "un serveur sans aucun titre", apply: nothing },
  "accueil-lent": { description: "les sources du héros répondent en 16 s : l'accueil attend, rien d'autre ne traîne", apply: (data) => { data.modes.slowResumeMs = "16000"; } },
  photos: { description: "le serveur laisse changer la photo depuis la TV", apply: photos },
  "rangee-longue": { description: "l'accueil : Reprendre, À suivre, puis « Dans votre bibliothèque » filtrée", apply: longTitle },
  "code-serveur": { description: "le serveur sert un code de jumelage, toujours en attente", apply: serverCode },
  "code-rapide": { description: "le serveur fait la connexion rapide, toujours en attente", apply: quickCode },
};
