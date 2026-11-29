#!/usr/bin/env node
// La séance de banc en DIRECT (Jellyfin seul, sans serveur Tentacle) : une VRAIE connexion à Jellyfin
// (`/Users/AuthenticateByName`) avec une identité d'appareil à nous, puis la forme que le moteur garde
// (`tentacle_token`, `tentacle_user`, `tentacle_direct_session`, sans `tentacle_server_url`).
//
//   node apps/desktop/recette/gpui/direct-session.mjs [Knaoxtest]   → ~/.cache/tentacle-coeur/recette/v4/session-direct-<compte>.json
//   BANC_JELLYFIN=http://127.0.0.1:5861 BANC_SESSION_TAG=-5861 … → …/session-direct-<compte>-5861.json (le clone de
//   `lecteur` SANS authentification héritée : D-19).
//
// Comptes de TEST du banc seulement (leurs secrets lus dans l'environnement du banc, jamais écrits ni dits).
import { execFileSync } from "node:child_process";
import { chmodSync, mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const JELLYFIN = process.env.BANC_JELLYFIN ?? "http://127.0.0.1:5449";
const user = process.argv[2] ?? "Knaoxtest";
const keep = join(process.env.HOME, ".cache/tentacle-coeur/recette/v4");
const [username, password] = execFileSync("bash", ["-c",
  `. "${process.env.HOME}/.cache/tentacle-test/refonte/banc/env.sh" ${user} >/dev/null 2>&1; printf '%s\\n%s' "$BANC_JF_USER" "$BANC_JF_PASSWORD"`],
{ encoding: "utf8" }).split("\n");
const deviceId = `recette-direct-${user}`;
const identity = `MediaBrowser Client="Tentacle TV - Desktop", Device="Desktop", DeviceId="${deviceId}", Version="1.50.0"`;
const login = await fetch(`${JELLYFIN}/Users/AuthenticateByName`, {
  method: "POST",
  headers: { "content-type": "application/json", authorization: identity },
  body: JSON.stringify({ Username: username, Pw: password }),
});
if (!login.ok) throw new Error(`connexion directe refusée (${user}) : ${login.status}`);
const body = await login.json();
const session = {
  token: body.AccessToken,
  user: body.User,
  storage: {
    tentacle_direct_session: JSON.stringify({ baseUrl: JELLYFIN, serverId: body.ServerId ?? null, deviceId }),
  },
};
mkdirSync(keep, { recursive: true, mode: 0o700 });
const file = join(keep, `session-direct-${user}${process.env.BANC_SESSION_TAG ?? ""}.json`);
writeFileSync(file, JSON.stringify(session));
chmodSync(file, 0o600);
console.log(`séance directe : ${file}`);
