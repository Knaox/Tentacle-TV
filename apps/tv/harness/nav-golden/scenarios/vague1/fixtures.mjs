/**
 * Vague 1 (31/12) : le bandeau « Pour vous », les reprises dessous, la demande depuis « Pour vous ».
 * Les réglages de l'accueil s'y GARDENT : ce que l'app écrit, le serveur le rend ensuite.
 */
function livingLayout(data, heroMode) {
  let layout = { ...(data.snapshot.extras?.homeLayout?.layout ?? {}), heroFixedItemId: null, heroMode };
  const served = data.snapshot.extras?.homeLayout ?? {};
  data.route("GET", /^\/api\/preferences\/home-layout$/, (req, res, { json }) => json(res, 200, { ...served, stored: true, layout }));
  data.route("PUT", /^\/api\/preferences\/home-layout$/, (req, res, { json, body }) => {
    layout = { ...layout, ...body };
    json(res, 200, { ok: true });
  });
}

/** Un serveur dont « Pour vous » arrive tard (ou au bout de `ms`). */
function lateReco(data, ms = 3000) {
  livingLayout(data, "reco");
  const page = data.snapshot.extras?.recoState ?? { state: "ready", generating: false, rows: [] };
  data.route("GET", /^\/api\/reco\/page$/, (req, res, { json }) => { setTimeout(() => json(res, 200, page), ms); });
}

export default {
  "accueil-vivant": { description: "les réglages de l'accueil se gardent d'une lecture à l'autre ; le bandeau part des reprises", apply: (data) => livingLayout(data, "resume") },
  "bandeau-pour-vous": { description: "le bandeau « Pour vous » déjà choisi, réglages gardés", apply: (data) => livingLayout(data, "reco") },
  "bandeau-pour-vous-tard": { description: "le bandeau « Pour vous » déjà choisi, la page de recommandations répond en 3 s", apply: (data) => lateReco(data) },
  "bandeau-pour-vous-tres-tard": { description: "le même, qui répond en 12 s", apply: (data) => lateReco(data, 12_000) },
  "bandeau-pour-vous-casse": { description: "le bandeau « Pour vous » déjà choisi, la page de recommandations répond 500", apply: (data) => {
    livingLayout(data, "reco");
    data.route("GET", /^\/api\/reco\/page$/, (req, res, { json }) => json(res, 500, { error: "banc" }));
  } },
  "pour-vous-hors-bibliotheque": { description: "le bandeau « Pour vous » choisi, sa rangée « Pour vous » sans aucun titre de la bibliothèque", apply: (data) => {
    livingLayout(data, "reco");
    const row = data.snapshot.extras?.recoState?.rows?.find((r) => r.key === "forYou");
    if (row) row.items = row.items.filter((item) => item.jellyfinItemId === null);
  } },
  "sans-reprise": { description: "le bandeau « Pour vous » choisi, et aucune reprise : pas de rangée vide dessous", apply: (data) => { data.setList("resume", []); livingLayout(data, "reco"); } },
};
