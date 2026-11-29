#!/usr/bin/env node
// D-2 / D-19 : le TRICKPLAY du bureau GPUI sur un VRAI flux réseau, mode SERVEUR (serveur Tentacle du banc, proxy
// `/api/jellyfin`) ET mode DIRECT (Jellyfin seul, `direct-session.mjs`). Le lecteur s'ouvre sur un épisode qui a un
// trickplay réel, le pointeur survole la barre à trois endroits ; chaque survol est pris par le SYSTÈME
// (`screencapture -l` : la couche vidéo comprise) et par le canal (`shot`). Le journal de l'app (`RUST_LOG`) est relu :
// une réponse 401/403 du trickplay y fait échouer l'épreuve. Référence CEF : vignette visible à ~89 ms, requête
// `…/trickplay/320/<n>.jpg?mediaSourceId=…&api_key=<jeton>` → 200.
//
//   node apps/desktop/recette/gpui/trickplay.mjs [--modes serveur,direct] [--theme dark] [--out <dossier>]
import { mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { bancSession } from "../ref/host.mjs";
import { resolveIds } from "../ref/ids.mjs";
import { captureWindow } from "../lib/agent.mjs";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const KEEP = `${process.env.HOME}/.cache/tentacle-coeur/recette/v4`;
const OUT = arg("out", `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1/anim/gpui-trickplay`);
const theme = arg("theme", "dark");
const ids = await resolveIds(await bancSession("Knaoxtest"));
const episode = ids.trickplayEpisode;
if (!episode) throw new Error("aucun épisode à trickplay trouvé au banc");
mkdirSync(OUT, { recursive: true });
const verdicts = [];
for (const mode of arg("modes", "serveur,direct").split(",")) {
  // `direct-5861` : le clone de Jellyfin de `lecteur` SANS authentification héritée (D-19 : `api_key=` y vaut 401).
  const files = { serveur: "session-Knaoxtest.json", direct: "session-direct-Knaoxtest.json", "direct-5861": "session-direct-Knaoxtest-5861.json" };
  const session = join(KEEP, files[mode]);
  const app = await openApp({ port: Number(arg("port", "5912")), session, env: [`TENTACLE_THEME=${theme}`, "TENTACLE_LANG=fr", "RUST_LOG=debug"] });
  const shots = [];
  try {
    await app.ask({ op: "waitCalm", ms: 12000 });
    // La modale « Nouveautés » d'un profil neuf couvrirait le lecteur : fermée d'abord.
    await app.ask({ op: "key", key: "escape" });
    await app.ask({ op: "go", route: `/watch/${episode}` });
    await wait(6000);
    const bar = (await app.ask({ op: "find", name: "player.timeline" })).marks?.[0];
    if (!bar) { verdicts.push({ mode, verdict: "ÉCHEC", why: "pas de barre de lecture (player.timeline)" }); continue; }
    for (const [i, f] of [0.25, 0.5, 0.8].entries()) {
      const x = Math.round(bar.x + bar.width * f);
      const y = Math.round(bar.y + bar.height / 2);
      await app.ask({ op: "pointer", x: x - 40, y });
      await wait(150);
      await app.ask({ op: "pointer", x, y });
      await wait(900);
      const file = join(OUT, `${mode}-${theme}-${i}.png`);
      const ok = captureWindow(app.pid, file);
      await app.ask({ op: "shot", path: join(OUT, `${mode}-${theme}-${i}-canal.png`) });
      shots.push({ f, ok, file });
    }
  } finally {
    await app.close();
  }
  const journal = (() => { try { return readFileSync(app.journal, "utf8"); } catch { return ""; } })();
  const lines = journal.split("\n").filter((l) => /trickplay/i.test(l));
  const refused = lines.filter((l) => /\b(401|403)\b/.test(l));
  // Les adresses demandées, jeton masqué (la route dit QUI sert la planche : relais du serveur ou Jellyfin direct).
  const mask = (l) => l.replace(/((?:api_key|ApiKey)=)[^&\s]+/gi, "$1***").slice(-220);
  verdicts.push({ mode, shots: shots.map((s) => s.file), trickplayLines: lines.length, sample: lines.slice(0, 2).map(mask), refused: refused.slice(0, 3).map(mask) });
}
console.log(JSON.stringify(verdicts, null, 1));
process.exit(0);
