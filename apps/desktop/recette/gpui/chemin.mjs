#!/usr/bin/env node
// Le CHEMIN DE DAMIEN de bout en bout sur le bureau GPUI (session `recette`, vague 4), depuis un profil VIDE :
// bienvenue → connexion → accueil → survol d'une carte → fiche film → fiche série → « Lire » → retour.
// Chaque geste est joué AUX COORDONNÉES de la référence CEF (un bureau identique y répond pareil) ; chaque étape
// est capturée et posée à côté de la capture de référence. Le mot de passe du banc n'est jamais imprimé.
//
//   node apps/desktop/recette/gpui/chemin.mjs --out <dossier jetable> [--server http://127.0.0.1:13001 | http://127.0.0.1:5449]
//        [--theme dark|light] [--port 5794] [--account Knaoxtest]
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { bancSession } from "../ref/host.mjs";
import { resolveIds } from "../ref/ids.mjs";
import { openApp } from "./app.mjs";

const arg = (name, fallback) => {
  const at = process.argv.indexOf(`--${name}`);
  return at > 0 ? process.argv[at + 1] : fallback;
};
const REF = `${process.env.HOME}/.cache/tentacle-coeur/reference/cef-0660079d1`;
const out = arg("out", "");
const server = arg("server", "http://127.0.0.1:13001");
const theme = arg("theme", "dark");
const account = arg("account", "Knaoxtest");
const variant = `${theme === "light" ? "clair" : "sombre"}-sans-verre`;
mkdirSync(join(out, "paires"), { recursive: true });
const wait = (ms) => new Promise((done) => setTimeout(done, ms));
const [username, password] = execFileSync("bash", ["-c", `. "${process.env.HOME}/.cache/tentacle-test/refonte/banc/env.sh" ${account} >/dev/null 2>&1; printf '%s\\n%s' "$BANC_JF_USER" "$BANC_JF_PASSWORD"`], { encoding: "utf8" }).split("\n");
const ids = await resolveIds(await bancSession(account));

/** Le centre d'un contrôle de la référence : `dir` = zone/route, `file` = page ou etat-…, `pick(controls)`. */
function refPoint(dir, file, pick) {
  const path = join(REF, dir, variant, `${file}.dom.json`);
  if (!existsSync(path)) return null;
  const hit = pick(JSON.parse(readFileSync(path, "utf8")).controls);
  return hit ? { x: hit.r[0] + hit.r[2] / 2, y: hit.r[1] + hit.r[3] / 2 } : null;
}
const byLabel = (label) => (c) => [...c.buttons, ...c.links].find((e) => e["aria-label"] === label || e.label === label || e.label.startsWith(label) || (e["aria-label"] ?? "").startsWith(label));

const app = await openApp({ port: Number(arg("port", "5794")), env: [`TENTACLE_THEME=${theme}`] });
let n = 0;
async function step(name, refImage, note = "") {
  await app.ask({ op: "waitCalm", ms: 9000 });
  const state = await app.ask({ op: "state" });
  const shot = join(out, `${String(++n).padStart(2, "0")}-${name}.png`);
  const taken = await app.ask({ op: "shot", path: shot });
  const ref = refImage ? join(REF, refImage.replace("{v}", variant)) : null;
  if (taken.ok && ref && existsSync(ref)) {
    try { execFileSync("magick", [ref, "-resize", "720x", shot, "-resize", "720x", "+append", join(out, "paires", `${String(n).padStart(2, "0")}-${name}.png`)]); } catch { /* sans ImageMagick */ }
  }
  console.log(`${String(n).padStart(2, "0")} ${name} : route ${state.route ?? "?"}${state.modal ? " (modale)" : ""}${taken.ok ? "" : ` — capture ${taken.error}`} ${note}`);
  return state;
}
const at = async (op, point, extra = {}) => (point ? app.ask({ op, x: point.x, y: point.y, ...extra }) : { ok: false, error: "pas de point de référence" });
try {
  // 1. Profil vide : « Bienvenue ».
  await step("bienvenue", "comptes/bienvenue/{v}/page.png");
  await at("click", refPoint("comptes/bienvenue", "page", (c) => c.fields[0]));
  await app.ask({ op: "type", text: server });
  await step("bienvenue-saisie", "comptes/bienvenue/{v}/etat-saisie.png");
  await app.ask({ op: "key", key: "enter" });
  await wait(2500);
  // 2. Connexion.
  await step("connexion", "comptes/connexion/{v}/page.png");
  await at("click", refPoint("comptes/connexion", "page", (c) => c.fields[0]));
  await app.ask({ op: "type", text: username });
  await at("click", refPoint("comptes/connexion", "page", (c) => c.fields[1]));
  await app.ask({ op: "type", text: password });
  await step("connexion-saisie", "comptes/connexion/{v}/etat-saisie.png");
  await app.ask({ op: "key", key: "enter" });
  await wait(4000);
  // 3. Accueil (ou « Qui regarde ? »).
  const home = await step("accueil", "parcourir/accueil/{v}/page.png");
  if (home.route !== "/") console.log(`   ⚠ après la connexion, la route est ${home.route}`);
  await app.ask({ op: "wheel", x: 720, y: 600, dy: -700 });
  await wait(900);
  await step("accueil-defile", "parcourir/accueil/{v}/page.y00800.png", "(molette −700 pt ; la référence est à 800)");
  await app.ask({ op: "wheel", x: 720, y: 600, dy: 700 });
  await wait(700);
  // 4. Survol d'une carte (la première vignette de « Là où vous en étiez », aux coordonnées de la référence).
  await at("pointer", { x: 216, y: 982 });
  await wait(1400);
  await step("accueil-survol", "parcourir/accueil/{v}/etat-survol-vignette.png");
  await wait(2500);
  await step("accueil-apercu", "parcourir/accueil-apercu/{v}/etat-apercu-vignette.png", "(pointeur tenu 4 s : la mini-carte d'aperçu)");
  await at("pointer", { x: 2, y: 898 });
  // 5. Fiche d'un film, puis d'une série.
  await app.ask({ op: "go", route: `/media/${ids.film}` });
  await step("fiche-film", "fiche/film/{v}/page.png");
  await app.ask({ op: "go", route: `/media/${ids.serie}` });
  await step("fiche-serie", "fiche/serie/{v}/page.png");
  await app.ask({ op: "wheel", x: 720, y: 600, dy: -800 });
  await wait(900);
  await step("fiche-serie-saisons", "fiche/serie/{v}/page.y00800.png", "(défilée de 800 pt : saisons et épisodes)");
  // 6. « Lire » depuis la fiche du film (le bouton de la référence), puis les commandes.
  await app.ask({ op: "go", route: `/media/${ids.film}` });
  await app.ask({ op: "waitCalm", ms: 8000 });
  const play = refPoint("fiche/film", "page", (c) => c.buttons.find((b) => /^(Lecture|Reprendre)/.test(b["aria-label"] ?? "")));
  await at("click", play);
  await wait(1200);
  await step("lecture-chargement", null, "(1,2 s après « Lire »)");
  await wait(3500);
  const watching = await step("lecture", "lecteur/film/{v}/etat-lecture-commandes.png");
  if (!String(watching.route).startsWith("/watch/")) console.log("   ⚠ « Lire » n'a pas mené au lecteur");
  await at("pointer", { x: 700, y: 420 });
  await app.ask({ op: "key", key: "space" });
  await wait(700);
  await at("pointer", { x: 720, y: 430 });
  await step("lecture-pause", "lecteur/film/{v}/page.png");
  await at("click", refPoint("lecteur/film", "page", byLabel("Paramètres")));
  await wait(900);
  await step("lecture-panneau", "lecteur/film/{v}/etat-panneau-parametres.png");
  await app.ask({ op: "key", key: "escape" });
  await wait(600);
  await app.ask({ op: "key", key: "escape" });
  await wait(1500);
  // 7. Retour.
  const back = await step("retour", "fiche/film/{v}/page.png");
  console.log(`   retour : ${back.route}`);
} finally {
  const fronts = await app.close();
  console.log(`premier plan : avant « ${fronts.before} », après « ${fronts.after} » ; journal : ${app.journal}`);
}
process.exit(0);
