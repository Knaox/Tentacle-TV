/**
 * Le BANC de la porte du moteur : ce que coûte un aller-retour depuis React Native, sur l'appareil
 * et dans la configuration (Debug, Release) où il tourne.
 *
 * Absent de l'app livrée : `coreBoot.ts` ne le charge que si `EXPO_PUBLIC_CORE_BENCH` est posée AU
 * MOMENT de construire le JavaScript, avec l'adresse où envoyer le relevé :
 *
 *   node apps/mobile/scripts/core-bench-sink.mjs            # reçoit et affiche le relevé
 *   EXPO_PUBLIC_CORE_BENCH=http://127.0.0.1:3951 …          # construire l'app avec
 *
 * `EXPO_PUBLIC_CORE_BENCH_TLS` (adresses HTTPS de Jellyfin, séparées par des virgules) y ajoute ce
 * que le moteur en dit : un certificat valable doit passer, un mauvais doit être refusé. Sur
 * Android, c'est la seule épreuve du vérificateur de rustls et de ses règles R8.
 *
 * Compte d'essai seulement. Le relevé porte des durées, des tailles et la forme des réponses :
 * jamais un jeton.
 */
import { Platform } from "react-native";
import { MOBILE_CLIENT_NAME, MOBILE_DEVICE_NAME, MOBILE_VERSION } from "./deviceIdentity";
import { getCoreSession, readyCoreDoor, startCoreSession, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { ask, type CoreDoor, type Intent } from "@tentacle-tv/core";
import { nativeCoreHabit } from "@tentacle-tv/core-native";

export interface BenchRow {
  name: string;
  count: number;
  medianMs: number;
  p95Ms: number;
  minMs: number;
  maxMs: number;
  /** La taille de la réponse, en caractères ; absente d'une mesure composée. */
  chars?: number;
  /** La part du `JSON.parse` dans la médiane, quand elle est mesurée à part. */
  parseMedianMs?: number;
  /** La moyenne par aller-retour selon l'horloge MURALE : elle doit recouper la médiane. */
  wallMeanMs?: number;
}

const now = (): number => performance.now();
const sleep = (ms: number): Promise<void> => new Promise((resolve) => setTimeout(resolve, ms));
const round = (ms: number): number => Math.round(ms * 100) / 100;

/** Le quantile au rang le plus proche : une mesure réelle, jamais interpolée. */
export function quantile(sorted: readonly number[], q: number): number {
  return sorted[Math.min(sorted.length - 1, Math.max(0, Math.ceil(q * sorted.length) - 1))] ?? 0;
}

export function summarize(name: string, samples: readonly number[]): BenchRow {
  const sorted = [...samples].sort((a, b) => a - b);
  return {
    name, count: sorted.length, medianMs: round(quantile(sorted, 0.5)), p95Ms: round(quantile(sorted, 0.95)),
    minMs: round(sorted[0] ?? 0), maxMs: round(sorted[sorted.length - 1] ?? 0),
  };
}

/** L'identité est déjà donnée au natif par la porte de l'app : celle-ci ne sert qu'à s'y brancher. */
const BENCH_DEVICE = { platform: "mobile", deviceName: MOBILE_DEVICE_NAME, clientName: MOBILE_CLIENT_NAME, appVersion: MOBILE_VERSION } as const;

/** `count` allers-retours de suite, chacun attendu : l'intention en texte, la réponse relue. */
async function roundTrips(name: string, intent: Intent, count: number): Promise<BenchRow> {
  const habit = nativeCoreHabit(BENCH_DEVICE)!;
  const total: number[] = [];
  const parse: number[] = [];
  let chars = 0;
  const wallStart = Date.now();
  for (let i = 0; i < count; i++) {
    const start = now();
    const json = await habit.dispatch(JSON.stringify(intent));
    const received = now();
    const reply = JSON.parse(json) as { status: string; code?: string };
    const end = now();
    if (reply.status !== "ok") throw new Error(`${name} : ${reply.code}`);
    total.push(end - start);
    parse.push(end - received);
    chars = json.length;
  }
  const wallMeanMs = round((Date.now() - wallStart) / count);
  return { ...summarize(name, total), chars, parseMedianMs: summarize(name, parse).medianMs, wallMeanMs };
}

/**
 * Les rangées de l'accueil. Un type précis, pas `Intent` : mêler dans un même tableau des littéraux et un
 * étalement de l'union ENTIÈRE (plus de 900 intentions) dépasse TypeScript (TS2590).
 */
type HomeRowIntent = Extract<Intent, { domain: "library"; type: "homeResume" | "homeNextUp" | "homeWatched" | "homeLatest" }>;

/** L'accueil ENTIER : la page, puis toutes ses rangées de bibliothèque de front, comme un écran le ferait. */
async function wholeHome(door: CoreDoor): Promise<{ rows: string[]; requests: number }> {
  const page = await ask(door, { domain: "library", type: "homePage" });
  if (!page.ok) throw new Error(`library/homePage : ${page.code}`);
  const latest = page.data.rows.flatMap((row) => (row.library ? [row.library] : []));
  const intents: HomeRowIntent[] = [
    { domain: "library", type: "homeResume" }, { domain: "library", type: "homeNextUp" }, { domain: "library", type: "homeWatched" },
    ...latest.map((library): HomeRowIntent => ({ domain: "library", type: "homeLatest", parentId: library.id, collectionType: library.collectionType })),
  ];
  const answers = await Promise.all(intents.map((intent) => ask(door, intent)));
  const refused = answers.find((answer) => !answer.ok);
  if (refused && !refused.ok) throw new Error(`rangée de l'accueil : ${refused.code}`);
  return { rows: page.data.rows.map((row) => row.key), requests: 1 + intents.length };
}

async function repeated(name: string, count: number, work: () => Promise<unknown>): Promise<BenchRow> {
  const samples: number[] = [];
  for (let i = 0; i < count; i++) {
    const start = now();
    await work();
    samples.push(now() - start);
  }
  return summarize(name, samples);
}

/** Ce que le moteur dit d'une adresse HTTPS : l'identité du Jellyfin, ou le code du refus. */
async function tlsVerdicts(door: CoreDoor): Promise<Record<string, string>> {
  const verdicts: Record<string, string> = {};
  for (const baseUrl of (process.env.EXPO_PUBLIC_CORE_BENCH_TLS ?? "").split(",").filter(Boolean)) {
    const info = await ask(door, { domain: "session", type: "serverInfo", baseUrl });
    verdicts[baseUrl] = info.ok ? `ok ${info.data.version ?? ""}` : info.code;
  }
  return verdicts;
}

async function measure(): Promise<unknown> {
  const door = (await whenCoreDoorSettled()) ?? readyCoreDoor();
  if (!door) throw new Error("moteur absent ou en échec");
  // L'app livrée laisse le moteur sans session (`coreBoot.ts`) : c'est le banc qui l'ouvre.
  void startCoreSession();
  // Le lancement de l'app finit d'abord : on mesure la porte, pas la bousculade du démarrage.
  for (let waited = 0; !getCoreSession() && waited < 20_000; waited += 250) await sleep(250);
  await sleep(6_000);

  const current = await ask(door, { domain: "session", type: "current" });
  const page = await ask(door, { domain: "library", type: "homePage" });
  const route = await ask(door, { domain: "session", type: "jellyfinRoute" });
  const home = page.ok ? await wholeHome(door) : null;
  // Les services de l'hôte, éprouvés d'un coup : stockage, coffre, identité, classement de texte.
  const services = await ask(door, { domain: "probe", type: "platform", key: "tentacle_core_bench", value: "1" });
  const rows: BenchRow[] = [
    await roundTrips("session/current", { domain: "session", type: "current" }, 300),
    await repeated("session/current × 20 de front", 30, () =>
      Promise.all(Array.from({ length: 20 }, () => ask(door, { domain: "session", type: "current" })))),
    await roundTrips("probe/cards 20 (sans réseau)", { domain: "probe", type: "cards", count: 20 }, 100),
    await roundTrips("probe/cards 500 (sans réseau)", { domain: "probe", type: "cards", count: 500 }, 40),
    await roundTrips("probe/platform (services de l'hôte)", { domain: "probe", type: "platform", key: "tentacle_core_bench", value: "1" }, 30),
  ];
  if (page.ok) {
    // Sous la limite du serveur (1 000 requêtes d'API par minute, `rateLimitPolicy.ts`) : un accueil
    // entier en coûte une quinzaine, et un refus 429 fausserait tout. Un passage par minute.
    rows.push(await roundTrips("library/homePage", { domain: "library", type: "homePage" }, 30));
    rows.push(await repeated("accueil entier (page puis rangées de front)", 20, () => wholeHome(door)));
  }
  return {
    platform: Platform.OS, version: Platform.Version, dev: __DEV__,
    session: current.ok ? current.data && { mode: current.data.mode, userName: current.data.userName, providers: current.data.providers } : current.code,
    services: services.ok ? { vault: services.data.vault, sorted: services.data.sorted, device: services.data.device } : services.code,
    tls: await tlsVerdicts(door),
    route: route.ok ? { kind: route.data.kind, reason: route.data.reason } : route.code,
    homePage: page.ok ? { state: page.data.state, heroMode: page.data.heroMode, slides: page.data.heroSlides.length, rows: home?.rows, requests: home?.requests } : page.code,
    rows,
  };
}

/** Mesure une fois, envoie le relevé à `sink` ; ne lève jamais. */
export async function runCoreBench(sink: string): Promise<void> {
  const report = await measure().catch((error: unknown) => ({ error: error instanceof Error ? error.message : "inconnue" }));
  const body = JSON.stringify(report);
  console.log(`[coeur] banc ${body}`);
  await fetch(sink, { method: "POST", headers: { "Content-Type": "application/json" }, body }).catch(() => {});
}
