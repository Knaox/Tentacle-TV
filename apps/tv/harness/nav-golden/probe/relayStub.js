/* eslint-disable */
// Le relais de jumelage du banc : sans session, l'app s'ouvre sur le QR code et
// demande un code à `pair.tentacletv.app` dès l'ouverture. Le VRAI service borne
// ses demandes (429) et n'a pas à voir les scénarios : la sonde répond à sa
// place, toujours le même code, jamais confirmé. Tout le reste part au réseau.
const RELAY = "https://pair.tentacletv.app";
const real = global.fetch;

const reply = (status, body) =>
  Promise.resolve({ ok: status < 400, status, json: () => Promise.resolve(body), text: () => Promise.resolve(JSON.stringify(body)) });

global.fetch = (input, init) => {
  const url = typeof input === "string" ? input : String(input && input.url);
  if (!url.startsWith(RELAY)) return real(input, init);
  const path = url.slice(RELAY.length);
  if (path === "/generate") return reply(200, { code: "K7QM", expiresIn: 300 });
  if (path.startsWith("/status/")) return reply(200, { status: "pending" });
  // La connexion rapide (`/v2/…`) : le relais d'aujourd'hui ne la connaît pas.
  return reply(404, { error: "not_found" });
};
