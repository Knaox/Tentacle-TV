/**
 * Parité du MODE Octave avec le cœur Rust (`core/crates/tentacle-core/src/octave/mode/`)
 * — cas communs `core/parity/octave/mode.cases.json`. Chaque cas est l'intention
 * envoyée à la porte (`octave.modeLaunch`, `modeStay`, `modePage`, `modePath`,
 * `deviceSettings`) : le test Rust la rejoue par la porte. Les valeurs du
 * stockage de l'appareil qu'un cas porte (`startup`, `mirror`, `raw`, `theme`…)
 * n'entrent plus par l'intention : le test Rust les pose dans le stockage de
 * son hôte, où le cœur les lit lui-même.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  OCTAVE_AUTOSYNC_KEY, OCTAVE_LIQUID_GLASS_KEY, OCTAVE_SKIP_LAUNCH_PIN_KEY, OCTAVE_THEME_KEY, octaveAutoSyncOn, octaveLiquidGlassOf, octaveSkipLaunchPinOn,
  sanitizeOctaveTheme,
} from "../octaveDeviceSettings";
import { octaveLaunchAsked, octaveLaunchSkipsPicker } from "../octaveLaunchPin";
import { launchAvailability, launchesInOctave } from "./octaveLaunch";
import { parseOctaveLaunchMirror, parseSavedOctavePage, resumePath, resumeScroll, savedPageValid } from "./octavePageResume";
import { OCTAVE_BASE_PATH, octavePaths } from "./octavePaths";
import { octaveLanding, parseOctaveStartup, startupWantsOctave, tentaclePageEndsMode, type OctaveAvailabilityState } from "./octaveStartup";
import { octaveAbsenceEstablished, octaveMirrorNote, octaveStayVerdict, octaveSwitchShown, type OctaveModeFacts } from "./octaveStay";
import { OCTAVE_LAUNCH_MIRROR_KEY, OCTAVE_MODE_KEY, OCTAVE_PAGE_KEY, OCTAVE_STARTUP_KEY } from "./octaveStorageKeys";
import { OCTAVE_TAB_ROOTS, isOctaveTabRoot, octaveTabOf, type OctaveTab } from "./octaveTabs";

type Intent = { type: string } & Record<string, unknown>;

const OWNER = "srv|acc";
const STARTUPS = [null, "last", "octave", "tentacle", "Octave", ""];
const MIRRORS = [
  null, JSON.stringify({ owner: OWNER, available: true }), JSON.stringify({ owner: OWNER, available: false }), JSON.stringify({ owner: "srv|other", available: true }),
  "pas du json", JSON.stringify({ owner: 3, available: true }), JSON.stringify({ owner: OWNER, available: "yes" }), '"texte"', "null", "[]", "0",
];
const FRESH: OctaveAvailabilityState[] = [{ available: false, settled: false }, { available: true, settled: true }, { available: false, settled: true }];

function launches(): ParityInput<Intent>[] {
  const out: ParityInput<Intent>[] = [];
  let n = 0;
  for (const startup of STARTUPS) for (const lastWasOctave of [true, false]) for (const owner of [OWNER, null]) for (const mirror of MIRRORS) {
    n += 1;
    if (n % 2 === 0 && mirror !== null && owner !== null) continue;
    out.push({ name: `lancement n° ${n} — « ${startup ?? "absent"} », miroir ${mirror ?? "absent"}`, input: { type: "modeLaunch", startup, lastWasOctave, owner, mirror, fresh: FRESH[n % 3] } });
  }
  return out;
}

function stays(): ParityInput<Intent>[] {
  const out: ParityInput<Intent>[] = [];
  for (let bits = 0; bits < 64; bits += 1) {
    const on = (bit: number) => (bits & (1 << bit)) !== 0;
    out.push({ name: `maintien du mode n° ${bits}`, input: { type: "modeStay", fresh: { available: on(0), settled: on(1) }, failed: on(2), configKnown: on(3), offline: on(4), mirrorAvailable: on(5) } });
  }
  return out;
}

const NOW = 1_800_000_000_000;
const page = (fields: Record<string, unknown>) => JSON.stringify({ owner: OWNER, path: "/octave/album/abc?x=1", scrollTop: 320.6, savedAt: NOW - 5_000, ...fields });
const PAGES: ParityInput<Intent>[] = ([
  ["page récente du même compte", page({}), OWNER],
  ["autre compte", page({ owner: "srv|other" }), OWNER],
  ["sans session", page({}), null],
  ["trop ancienne", page({ savedAt: NOW - 31 * 24 * 3_600_000 }), OWNER],
  ["à la limite d'âge", page({ savedAt: NOW - 30 * 24 * 3_600_000 }), OWNER],
  ["datée du futur", page({ savedAt: NOW + 60_001 }), OWNER],
  ["datée d'une minute dans le futur", page({ savedAt: NOW + 60_000 }), OWNER],
  ["hors d'Octave", page({ path: "/settings" }), OWNER],
  ["adresse qui commence comme Octave", page({ path: "/octaves/x" }), OWNER],
  ["l'accueil d'Octave", page({ path: "/octave" }), OWNER],
  ["l'accueil avec une question", page({ path: "/octave?share=1" }), OWNER],
  ["défilement négatif", page({ scrollTop: -40 }), OWNER],
  ["défilement à la moitié", page({ scrollTop: 12.5 }), OWNER],
  ["défilement en texte", page({ scrollTop: "12" }), OWNER],
  ["date absente", page({ savedAt: undefined }), OWNER],
  ["date en texte", page({ savedAt: "hier" }), OWNER],
  ["adresse absente", JSON.stringify({ owner: OWNER }), OWNER],
  ["compte qui n'est pas un texte", page({ owner: 4 }), OWNER],
  ["illisible", "{oups", OWNER],
  ["nul", "null", OWNER],
  ["absente", null, OWNER],
] as const).map(([name, raw, owner]) => ({ name: `page gardée — ${name}`, input: { type: "modePage", raw, owner, now: NOW } }));

const PATHS = [
  "/octave", "/octave/", "/octave?x=1", "/octave#top", "/octave/search", "/octave/search?q=daft%20punk", "/octave/library/", "/octave/liked", "/octave/playlists", "/octave/playlist/abc",
  "/octave/device", "/octave/album/ext%3Asillon%3A1", "/octave/settings", "/octave/account", "/octavex", "/", "", "/settings", "/octave/search/extra/", "/octave//x",
];
const TABS: (OctaveTab | undefined)[] = [undefined, "home", "search", "library", "offline"];
const BUILDS: [string, string | undefined][] = [
  ["home", undefined], ["search", undefined], ["library", undefined], ["liked", undefined], ["playlists", undefined], ["import", undefined], ["device", undefined], ["settings", undefined],
  ["profiles", undefined], ["account", undefined], ["playlist", "abc-123"], ["externalPlaylist", "ext:sillon:pl/1 a&b"], ["mood", "calme é"], ["homeMix", "2026-11-12:mix!~*'()"],
  ["album", "ext:sillon:yt:AbC_1"], ["artist", "名前"], ["album", undefined], ["unknown", "x"], ["artist", ""],
];
const PATH_CASES: ParityInput<Intent>[] = [
  ...PATHS.flatMap((path, p) => [TABS[p % TABS.length], TABS[(p + 2) % TABS.length]].map((previous) => ({ name: `onglet de « ${path} » depuis ${previous ?? "rien"}`, input: { type: "modePath", path, ...(previous ? { previous } : {}) } }))),
  ...BUILDS.map(([name, id]) => ({ name: `adresse de ${name}(${id ?? ""})`, input: { type: "modePath", page: name, ...(id === undefined ? {} : { id }) } })),
  ...[[true, true], [true, false], [false, false], [false, true]].map(([modeOn, atHome]) => ({ name: `page de Tentacle, mode ${modeOn ? "allumé" : "éteint"}, ${atHome ? "à l'accueil" : "ailleurs"}`, input: { type: "modePath", modeOn, atHome } })),
];

function settings(): ParityInput<Intent>[] {
  const raws = [null, "0", "1", "true", "false", "", "same", "light", "dark", "Dark"];
  const out: ParityInput<Intent>[] = [];
  for (let n = 0; n < 48; n += 1) {
    out.push({
      name: `réglages de l'appareil n° ${n}`,
      input: {
        type: "deviceSettings", theme: raws[(n + 6) % raws.length], liquidGlass: raws[n % raws.length], tentacleLiquidGlass: n % 2 === 0, autoSync: raws[(n + 1) % 4],
        skipLaunchPin: raws[(n + 3) % 5], inOctave: n % 3 !== 0, requestPending: n % 5 === 0, asked: n % 4 < 2,
        startup: [null, "last", "octave", "tentacle", "Octave", ""][n % 6],
      },
    });
  }
  return out;
}

const INPUTS = [...launches(), ...stays(), ...PAGES, ...PATH_CASES, ...settings()];

function build(name: string, id: string | undefined): string | null {
  const entry = (octavePaths as Record<string, string | ((id: string) => string)>)[name];
  if (typeof entry === "string") return entry;
  return typeof entry === "function" && id !== undefined ? entry(id) : null;
}

function answer(intent: Intent): unknown {
  const i = intent as unknown as Record<string, never>;
  switch (intent.type) {
    case "modeLaunch": {
      const choice = parseOctaveStartup(i.startup);
      const wantsOctave = startupWantsOctave(choice, i.lastWasOctave);
      const mirror = parseOctaveLaunchMirror(i.mirror);
      const availability = launchAvailability(i.fresh, i.owner, mirror);
      return { choice, wantsOctave, mirror, launchesInOctave: launchesInOctave(wantsOctave, i.owner, mirror), availability, landing: octaveLanding(wantsOctave, availability) };
    }
    case "modeStay": {
      const facts = intent as unknown as OctaveModeFacts;
      return { verdict: octaveStayVerdict(facts), absenceEstablished: octaveAbsenceEstablished(facts), mirrorNote: octaveMirrorNote(facts), switchShown: octaveSwitchShown(facts) };
    }
    case "modePage": {
      const saved = parseSavedOctavePage(i.raw);
      return {
        saved, valid: savedPageValid(saved, i.owner, i.now, OCTAVE_BASE_PATH), resumePath: resumePath(saved, i.owner, i.now, OCTAVE_BASE_PATH),
        resumeScroll: resumeScroll(saved, i.owner, i.now, OCTAVE_BASE_PATH, saved?.path ?? ""),
      };
    }
    case "modePath": {
      const path = intent.path as string | undefined;
      const tab = path === undefined ? null : octaveTabOf(path, (intent.previous as OctaveTab | undefined) ?? "home");
      return {
        tab, tabRoot: path !== undefined && isOctaveTabRoot(path), tabRootPath: tab ? OCTAVE_TAB_ROOTS[tab] : null,
        built: typeof intent.page === "string" ? build(intent.page, intent.id as string | undefined) : null,
        endsMode: tentaclePageEndsMode((intent.modeOn as boolean | undefined) ?? false, (intent.atHome as boolean | undefined) ?? true),
      };
    }
    default: {
      const skipPin = octaveSkipLaunchPinOn(i.skipLaunchPin);
      const launch = { inOctave: i.inOctave as boolean, skipPin, request: i.requestPending ? "close" : null };
      return {
        theme: sanitizeOctaveTheme(i.theme), liquidGlass: octaveLiquidGlassOf(i.liquidGlass, i.tentacleLiquidGlass), autoSync: octaveAutoSyncOn(i.autoSync), skipLaunchPin: skipPin,
        startup: parseOctaveStartup(i.startup as string | null),
        launchSkipsPicker: octaveLaunchSkipsPicker(launch), launchAsked: octaveLaunchAsked(i.asked, launch),
        keys: {
          mode: OCTAVE_MODE_KEY, startup: OCTAVE_STARTUP_KEY, launchMirror: OCTAVE_LAUNCH_MIRROR_KEY, page: OCTAVE_PAGE_KEY, theme: OCTAVE_THEME_KEY, liquidGlass: OCTAVE_LIQUID_GLASS_KEY,
          autoSync: OCTAVE_AUTOSYNC_KEY, skipLaunchPin: OCTAVE_SKIP_LAUNCH_PIN_KEY, orderOutbox: "tentacle_octave_order_outbox",
        },
      };
    }
  }
}

describe("mode Octave — parité", () => {
  parityCases("octave/mode.cases.json", INPUTS, answer);
});
