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

/** Un serveur dont « Pour vous » arrive tard : le bandeau attend, sans montrer les reprises à la place. */
function lateReco(data) {
  livingLayout(data, "reco");
  const page = data.snapshot.extras?.recoState ?? { state: "ready", generating: false, rows: [] };
  data.route("GET", /^\/api\/reco\/page$/, (req, res, { json }) => { setTimeout(() => json(res, 200, page), 3000); });
}

export default {
  "accueil-vivant": { description: "les réglages de l'accueil se gardent d'une lecture à l'autre ; le bandeau part des reprises", apply: (data) => livingLayout(data, "resume") },
  "bandeau-pour-vous": { description: "le bandeau « Pour vous » déjà choisi, réglages gardés", apply: (data) => livingLayout(data, "reco") },
  "bandeau-pour-vous-tard": { description: "le bandeau « Pour vous » déjà choisi, la page de recommandations répond en 3 s", apply: lateReco },
  "sans-reprise": { description: "le bandeau « Pour vous » choisi, et aucune reprise : pas de rangée vide dessous", apply: (data) => { data.setList("resume", []); livingLayout(data, "reco"); } },
};
