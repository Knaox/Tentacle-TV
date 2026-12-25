/**
 * Parité du magasin du réglage « Vous regardez encore ? » avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/still_watching/store.rs`) : des
 * SUITES de gestes (écriture, relecture du compte, serveur sans la capacité,
 * copie relue) sur une copie locale de départ — la copie, ce qui est écrit
 * dans le stockage, ce qui part au serveur. Cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { DEFAULT_STILL_WATCHING_SETTINGS, type StillWatchingSettings } from "./stillWatchingSettings";
import { createStillWatchingStore, STILL_WATCHING_CACHE_KEY, type StillWatchingSnapshot } from "./stillWatchingStore";

type Event =
  /** `writeOk` : le serveur prend l'écriture. */
  | { t: "set"; patch: unknown; writeOk: boolean }
  /** `offline` : la relecture échoue ; sinon `remote` est ce que le serveur rend. */
  | { t: "resync"; offline: boolean; remote: unknown; writeOk: boolean }
  | { t: "markUnsupported" }
  /** La copie locale a changé ailleurs (`null` : effacée), puis elle est relue. */
  | { t: "rehydrate"; raw: string | null };
interface Input {
  /** Ce que le stockage rend au départ. */
  cache: string | null;
  events: Event[];
}
interface Step {
  snapshot: StillWatchingSnapshot;
  stored: string | null;
  notified: number;
  pushed: StillWatchingSettings[];
  reads: number;
}

const flush = (): Promise<void> => new Promise((resolve) => setTimeout(resolve, 0));

async function play(input: Input): Promise<{ initial: StillWatchingSnapshot; steps: Step[] }> {
  const data = new Map<string, string>();
  if (input.cache !== null) data.set(STILL_WATCHING_CACHE_KEY, input.cache);
  let notified = 0;
  let pushed: StillWatchingSettings[] = [];
  let reads = 0;
  let writeOk = true;
  let offline = false;
  let remote: unknown = null;
  const store = createStillWatchingStore({
    storage: { getItem: (key) => data.get(key) ?? null, setItem: (key, value) => void data.set(key, value) },
    readRemote: async () => {
      reads += 1;
      if (offline) throw new Error("hors ligne");
      return remote;
    },
    writeRemote: async (settings) => {
      pushed.push(settings);
      if (!writeOk) throw new Error("réseau");
    },
  });
  store.subscribe(() => { notified += 1; });
  const initial = store.readSnapshot();
  const steps: Step[] = [];
  for (const event of input.events) {
    notified = 0;
    pushed = [];
    reads = 0;
    if (event.t === "set") {
      writeOk = event.writeOk;
      store.set(event.patch as Partial<StillWatchingSettings>);
      await flush();
    } else if (event.t === "resync") {
      ({ writeOk, offline, remote } = event);
      await store.resync();
    } else if (event.t === "markUnsupported") store.markUnsupported();
    else {
      if (event.raw === null) data.delete(STILL_WATCHING_CACHE_KEY);
      else data.set(STILL_WATCHING_CACHE_KEY, event.raw);
      store.rehydrate();
    }
    steps.push({ snapshot: store.readSnapshot(), stored: data.get(STILL_WATCHING_CACHE_KEY) ?? null, notified, pushed, reads });
  }
  return { initial, steps };
}

const ACCOUNT = { stored: true, settings: { enabled: false, afterMs: 3_600_000, countdownMs: 30_000 } };
const set = (patch: unknown, writeOk = true): Event => ({ t: "set", patch, writeOk });
const resync = (remote: unknown, writeOk = true): Event => ({ t: "resync", offline: false, remote, writeOk });
const offline: Event = { t: "resync", offline: true, remote: null, writeOk: false };
const PROVEN = JSON.stringify({ supported: true, settings: DEFAULT_STILL_WATCHING_SETTINGS });

/** Les cas de `stillWatchingStore.test.ts`, puis les bords. */
const SCRIPTED: ParityInput<Input>[] = [
  { name: "sans copie locale : les défauts, la fonction se tait", input: { cache: null, events: [] } },
  { name: "le compte relu fait foi, la copie le garde pour le hors ligne", input: { cache: null, events: [resync(ACCOUNT), offline, { t: "rehydrate", raw: JSON.stringify({ supported: true, settings: ACCOUNT.settings }) }] } },
  { name: "une écriture est optimiste, et re-poussée si le serveur était injoignable", input: { cache: null, events: [set({ enabled: false }, false), resync(ACCOUNT), resync(ACCOUNT)] } },
  { name: "une écriture re-poussée sans succès attend la relecture suivante", input: { cache: null, events: [set({ afterMs: 7_200_000 }, false), resync(ACCOUNT, false), resync(ACCOUNT, false), resync(ACCOUNT)] } },
  { name: "un serveur qui ne déclare pas la capacité éteint la fonction, copie comprise", input: { cache: PROVEN, events: [{ t: "markUnsupported" }, { t: "markUnsupported" }] } },
  { name: "une écriture identique ne réécrit rien, mais part au serveur", input: { cache: PROVEN, events: [set({ enabled: true }), set({})] } },
  { name: "une réponse méconnaissable ne touche à rien", input: { cache: PROVEN, events: [resync(null), resync(5), resync("ok"), resync({}), resync({ settings: "x" }), resync([{ settings: {} }])] } },
  { name: "« settings » nul ou tableau : un objet pour JavaScript, donc les défauts", input: { cache: JSON.stringify({ supported: false, settings: ACCOUNT.settings }), events: [resync({ settings: null }), set({ enabled: false }), resync({ settings: [] })] } },
  { name: "la copie effacée ailleurs : retour aux défauts, fonction muette", input: { cache: PROVEN, events: [{ t: "rehydrate", raw: null }, { t: "rehydrate", raw: null }, { t: "rehydrate", raw: "pas du JSON" }] } },
];

/** Un hasard REJOUABLE (mulberry32) : les mêmes suites à chaque passage. */
function seeded(seed: number): () => number {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const random = seeded(20261112);
const pick = <V,>(list: readonly V[]): V => list[Math.floor(random() * list.length)];

/** La copie locale : absente, illisible, d'une autre forme, à moitié remplie, saine. */
const CACHES: Array<string | null> = [
  null, "", "pas du JSON", "null", "5", "[1,2]", "\"texte\"", "{}", PROVEN,
  "{\"supported\":true}", "{\"supported\":\"true\",\"settings\":{\"afterMs\":1}}", "{\"settings\":{\"enabled\":false}}", "{\"supported\":true,\"settings\":null}",
  " {\"supported\":true,\"settings\":{\"enabled\":false,\"afterMs\":3600000,\"countdownMs\":30000},\"autre\":1}\n",
  "{\"supported\":false,\"settings\":{\"enabled\":true,\"afterMs\":7200000.4,\"countdownMs\":\"30000\"}}",
];
const PATCHES: unknown[] = [
  { enabled: false }, { enabled: true }, { afterMs: 7_200_000 }, { countdownMs: 30_000 }, { afterMs: 1 }, { countdownMs: null }, { afterMs: "x", enabled: 0 },
  {}, null, 5, "ab", [false], { inconnu: 1 }, { afterMs: 3_600_000.6, countdownMs: 60_000 }, { enabled: false, afterMs: 10_800_000, countdownMs: 10_000 },
];
const REMOTES: unknown[] = [
  ACCOUNT, ACCOUNT, { stored: false, settings: DEFAULT_STILL_WATCHING_SETTINGS }, { settings: { afterMs: 1e9 } }, { settings: { enabled: true, countdownMs: 60_000 } },
  { settings: null }, { settings: [] }, { settings: "x" }, {}, null, 5, "ok", [{ settings: {} }],
];

const RANDOM: ParityInput<Input>[] = [];
for (let i = 0; i < 90; i++) {
  const events: Event[] = [];
  const count = 3 + Math.floor(random() * 6);
  for (let j = 0; j < count; j++) {
    const roll = random();
    if (roll < 0.35) events.push(set(pick(PATCHES), random() < 0.6));
    else if (roll < 0.62) events.push(resync(pick(REMOTES), random() < 0.7));
    else if (roll < 0.74) events.push(offline);
    else if (roll < 0.86) events.push({ t: "markUnsupported" });
    else events.push({ t: "rehydrate", raw: pick(CACHES) });
  }
  RANDOM.push({ name: `suite ${i}`, input: { cache: CACHES[i % CACHES.length], events } });
}

const INPUTS = [...SCRIPTED, ...RANDOM];
// Le magasin est asynchrone (le réseau) : les suites sont jouées d'abord, la parité relit ce qu'elles ont rendu.
const PLAYED = new Map<Input, Awaited<ReturnType<typeof play>>>();
for (const { input } of INPUTS) PLAYED.set(input, await play(input));

describe("magasin du réglage « Vous regardez encore ? » — parité", () => {
  parityCases("playback/stillWatching.store.cases.json", INPUTS, (input) => PLAYED.get(input));
});
