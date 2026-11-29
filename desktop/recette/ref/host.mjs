// L'hôte de la RÉFÉRENCE (session `recette`, vague 4) : l'app CEF FIGÉE lancée depuis son clone AGENT
// (`LSUIElement`), en arrière-plan, muette, profil jetable, sous le verrou `cef-ref.lock`, garde du premier plan
// par PID ; ou l'ancien web du même commit sous Chrome sans tête. La séance du banc est GARDÉE (une connexion
// par compte, relue d'un fichier 0600 hors dépôt) : le banc refuse les connexions rapprochées (429).
import { execFileSync, spawn } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { agentExecutable, captureWindow, frontName, frontPid, screenLocked } from "../lib/agent.mjs";
import { closeBrowser, connectPage, sleep } from "../lib/cdp.mjs";

const HOME = process.env.HOME;
export const SERVER = process.env.BANC_SERVER_URL ?? "http://127.0.0.1:13001";
export const CEF_APP = process.env.CEF_APP ?? `${HOME}/.cache/tentacle-cef/build/perf-dist/Tentacle.app`;
export const CEF_WEB_ROOT = process.env.CEF_WEB_ROOT ?? `${HOME}/.cache/tentacle-coeur/perf/web-cef-dist`;
const LOCK = `${HOME}/.cache/tentacle-coeur/cef-ref.lock`;
const KEEP = `${HOME}/.cache/tentacle-coeur/recette/v4`;
const REF_VERSION = "1.50.0";

/** La séance gardée d'un compte du banc : relue si le serveur l'accepte encore, sinon UNE connexion. */
export async function bancSession(user) {
  mkdirSync(KEEP, { recursive: true, mode: 0o700 });
  const file = join(KEEP, `session-${user}.json`);
  if (existsSync(file)) {
    const kept = JSON.parse(readFileSync(file, "utf8"));
    const check = await fetch(`${SERVER}/api/preferences/reco`, { headers: { authorization: `Bearer ${kept.token}` } }).catch(() => null);
    if (check?.ok) return kept;
  }
  const [username, password] = execFileSync("bash", ["-c",
    `. "${HOME}/.cache/tentacle-test/refonte/banc/env.sh" ${user} >/dev/null 2>&1; printf '%s\\n%s' "$BANC_JF_USER" "$BANC_JF_PASSWORD"`],
  { encoding: "utf8" }).split("\n");
  const login = await fetch(`${SERVER}/api/auth/login`, {
    method: "POST",
    headers: { "content-type": "application/json", "user-agent": "tentacle-recette" },
    body: JSON.stringify({ username, password, deviceId: `recette-v4-${user}` }),
  });
  if (!login.ok) throw new Error(`connexion au banc refusée (${user}) : ${login.status}`);
  const body = await login.json();
  const account = body.User ?? body.user;
  // L'invitation de la galerie d'avatars (une fois par sujet et par appareil) s'ouvrirait sur chaque profil jetable
  // et prendrait le pointeur ou la molette au milieu d'une mesure : marquée déjà vue pour le compte du banc.
  const storage = { tentacle_avatar_invite_seen: JSON.stringify([account?.Id].filter(Boolean)) };
  const session = { server: SERVER, token: body.AccessToken ?? body.token, user: account, storage };
  writeFileSync(file, JSON.stringify(session));
  chmodSync(file, 0o600);
  return session;
}

/**
 * La LANGUE DU COMPTE est une préférence du serveur (`/api/preferences/language`), partagée par toutes les sessions
 * du banc : une autre session l'a passée en anglais le 16/11 (toute la référence sortait en anglais). On ne touche
 * jamais à cet état partagé : la page reçoit la langue de la passe (`REF_LANG`, `fr` par défaut), et une écriture
 * de la page (rare) est répondue sans partir au serveur.
 */
export async function pinLanguage(cdp, lang = process.env.REF_LANG ?? "fr") {
  // `REF_RECO_SPOTLIGHT=1` : MAQUETTE de la bannière de « Pour vous » (D-17). Le banc n'a pas de clé TMDB : sa page de
  // reco n'a ni rangée `forYou` ni `featured`, et CEF n'y monte pas `RecoSpotlight`. On lui rend la page du serveur
  // ENRICHIE : reco dite prête, une rangée `forYou` (copie de la première rangée réelle) et son premier titre à la une.
  // Le cadre, les couches et les animations sont ceux de CEF ; le contenu, des titres réels de la bibliothèque.
  const spotlight = process.env.REF_RECO_SPOTLIGHT === "1";
  const patterns = [{ urlPattern: "*/api/preferences/language*", requestStage: "Request" }];
  if (spotlight) patterns.push({ urlPattern: "*/api/reco/page*", requestStage: "Response" });
  // `REF_MANY_SEASONS=1` : MAQUETTE pour D-10. Le banc n'a pas de série à plus de 3 saisons : le carrousel des saisons
  // de CEF ne déborde jamais et n'a ni flèches ni bords fondus. La liste des saisons est rendue démultipliée (24
  // onglets « Saison N », chacun renvoyant à une vraie saison) pour que CEF montre SES flèches et SES fondus.
  const manySeasons = process.env.REF_MANY_SEASONS === "1";
  if (manySeasons) patterns.push({ urlPattern: "*/Shows/*/Seasons*", requestStage: "Response" });
  await cdp.send("Fetch.enable", { patterns });
  cdp.on("Fetch.requestPaused", async ({ requestId, request, responseStatusCode, responseHeaders }) => {
    try {
      if (/\/Shows\/[^/]+\/Seasons/.test(request.url)) {
        const raw = await cdp.send("Fetch.getResponseBody", { requestId });
        const page = JSON.parse(raw.base64Encoded ? Buffer.from(raw.body, "base64").toString("utf8") : raw.body);
        const real = (page.Items ?? []).filter((it) => (it.IndexNumber ?? 0) > 0);
        if (responseStatusCode === 200 && real.length) {
          const extra = Array.from({ length: 24 - real.length }, (_, k) => ({ ...real[k % real.length], Id: `${real[k % real.length].Id.slice(0, 28)}${(0xf000 + k).toString(16)}`, IndexNumber: real.length + k + 1, Name: `Saison ${real.length + k + 1}` }));
          page.Items = [...page.Items, ...extra];
          page.TotalRecordCount = page.Items.length;
        }
        return cdp.send("Fetch.fulfillRequest", { requestId, responseCode: responseStatusCode ?? 200, responseHeaders,
          body: Buffer.from(JSON.stringify(page)).toString("base64") });
      }
      if (request.url.includes("/api/reco/page")) {
        const raw = await cdp.send("Fetch.getResponseBody", { requestId });
        const page = JSON.parse(raw.base64Encoded ? Buffer.from(raw.body, "base64").toString("utf8") : raw.body);
        const source = (page.rows ?? []).find((r) => r.items?.length >= 3);
        if (responseStatusCode === 200 && source) {
          Object.assign(page, { state: "ready", tmdbConfigured: true, personalized: true });
          page.rows = [{ ...source, key: "forYou", why: undefined }, ...page.rows];
          page.featured = { item: source.items[0], rowKey: "forYou" };
        }
        return cdp.send("Fetch.fulfillRequest", { requestId, responseCode: responseStatusCode ?? 200, responseHeaders,
          body: Buffer.from(JSON.stringify(page)).toString("base64") });
      }
      const body = request.method === "GET" ? JSON.stringify({ language: lang }) : "";
      return cdp.send("Fetch.fulfillRequest", { requestId, responseCode: request.method === "GET" ? 200 : 204,
        responseHeaders: [{ name: "content-type", value: "application/json" }, { name: "access-control-allow-origin", value: request.headers?.Origin ?? request.headers?.origin ?? "*" }, { name: "access-control-allow-credentials", value: "true" }],
        body: Buffer.from(body).toString("base64") });
    } catch {
      return cdp.send("Fetch.continueRequest", { requestId }).catch(() => null);
    }
  });
}

/** Pose les clés (et la séance, si elle est donnée) dans l'origine de la page ouverte. */
export async function seed(cdp, { session, keys, cookieUrl }) {
  const all = { tentacle_language: process.env.REF_LANG ?? "fr", ...keys };
  if (session) {
    await cdp.send("Network.enable");
    await cdp.send("Network.setCookie", { name: "tentacle_token", value: session.token, url: cookieUrl ?? session.server, path: "/" });
    await cdp.send("Network.disable");
    Object.assign(all, { tentacle_token: session.token, tentacle_user: JSON.stringify(session.user) });
  }
  await cdp.eval(`(() => { for (const [k, v] of Object.entries(${JSON.stringify(all)})) { if (v === null) localStorage.removeItem(k); else localStorage.setItem(k, v); } return true; })()`);
}

/** La page se pose : texte et images stables 600 ms (12 s au plus), polices prêtes, puis l'attente demandée. */
export async function settle(cdp, wait = 800) {
  let last = "";
  for (let step = 0, stable = 0; step < 60 && stable < 3; step++) {
    await sleep(200);
    const now = await cdp.eval("(document.body?.innerText ?? '').length + ':' + [...document.images].filter((i) => i.complete).length + '/' + document.images.length + ':' + document.getElementsByTagName('*').length").catch(() => "");
    stable = now === last ? stable + 1 : 0;
    last = now;
  }
  await cdp.eval("document.fonts.ready.then(() => true)").catch(() => null);
  await sleep(wait);
}

/**
 * L'app CEF de référence. `glass` : verre allumé (défaut de la 1.50) ou coupé (`TENTACLE_LIQUID_GLASS=off`).
 * `serverUrl: null` : aucune adresse posée (l'écran « Bienvenue », le choix du serveur).
 */
export async function launchCef({ port, glass = false, serverUrl = SERVER, size = "1440x900" }) {
  if (screenLocked()) throw Object.assign(new Error("écran verrouillé : l'app CEF ne se capture pas"), { code: 75 });
  try {
    mkdirSync(LOCK);
  } catch {
    throw Object.assign(new Error(`une autre app CEF de référence tourne (${LOCK})`), { code: 3 });
  }
  const dirs = mkdtempSync(join(tmpdir(), "recette-ref-"));
  const env = { ...process.env, TENTACLE_MUTE: "1", TENTACLE_BENCH_INACTIVE: "1" };
  if (glass) delete env.TENTACLE_LIQUID_GLASS;
  else env.TENTACLE_LIQUID_GLASS = "off";
  delete env.TENTACLE_ALLOW_SOUND;
  const args = ["--url=tentacle://app/", `--web-root=${CEF_WEB_ROOT}`, `--profile=${dirs}/profile`, `--user-data=${dirs}/user-data`,
    `--devtools-port=${port}`, `--app-version=${REF_VERSION}`, `--size=${size}`, "--fake-video=off", "--mute", "--background"];
  if (serverUrl) args.push(`--server-url=${serverUrl}`);
  const front = frontName();
  const child = spawn(agentExecutable(`${CEF_APP}/Contents/MacOS/Tentacle`), args, { env, stdio: "ignore" });
  let closed = false;
  const cleanup = () => {
    if (closed) return;
    closed = true;
    if (child.exitCode === null) child.kill("SIGKILL");
    rmSync(dirs, { recursive: true, force: true });
    rmSync(LOCK, { recursive: true, force: true });
  };
  process.on("exit", cleanup);
  // Garde : NOTRE app passe devant → arrêt immédiat, rien de plus ne se joue.
  const guard = setInterval(() => {
    if (frontPid() === child.pid) {
      console.error("ARRÊT : l'app de référence est passée devant");
      cleanup();
      process.exit(3);
    }
  }, 250);
  guard.unref();
  const cdp = await connectPage(port);
  await pinLanguage(cdp);
  await sleep(1500);
  return {
    kind: "cef", cdp, child, front,
    shot: (file) => captureWindow(child.pid, file),
    async close() {
      clearInterval(guard);
      cdp.close();
      await closeBrowser(child, port).catch(() => null);
      cleanup();
      return { before: front, after: frontName() };
    },
  };
}

/** L'ancien web du même commit sous Chrome sans tête (fenêtre 1440 × 900, échelle 2) — quand cela suffit. */
export async function launchChrome({ port, base, size = [1440, 900] }) {
  const CHROME = process.env.CHROME_BIN ?? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
  const profile = mkdtempSync(join(tmpdir(), "recette-web-"));
  const child = spawn(CHROME, ["--headless=new", `--remote-debugging-port=${port}`, `--user-data-dir=${profile}`, "--no-first-run",
    "--mute-audio", "--hide-scrollbars", `--window-size=${size[0]},${size[1]}`, "--force-device-scale-factor=2", "--disable-extensions",
    "--disable-background-networking", "about:blank"], { stdio: "ignore" });
  process.on("exit", () => {
    child.kill("SIGTERM");
    rmSync(profile, { recursive: true, force: true });
  });
  const cdp = await connectPage(port);
  await cdp.send("Page.enable");
  await cdp.send("Emulation.setDeviceMetricsOverride", { width: size[0], height: size[1], deviceScaleFactor: 2, mobile: false });
  await cdp.send("Page.navigate", { url: `${base}/login` });
  await sleep(800);
  return {
    kind: "chrome", cdp, child, front: frontName(),
    async shot(file) {
      const { data } = await cdp.send("Page.captureScreenshot", { format: "png" });
      if (!data) return false;
      writeFileSync(file, Buffer.from(data, "base64"));
      return true;
    },
    async close() {
      cdp.close();
      await closeBrowser(child, port).catch(() => null);
      return { before: "", after: frontName() };
    },
  };
}
