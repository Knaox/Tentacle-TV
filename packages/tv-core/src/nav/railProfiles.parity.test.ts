/**
 * Parité du rail PAR PROFIL (format stocké, magasin, préconfiguration) avec le
 * cœur Rust (`core/crates/tentacle-core/src/accounts/rail/`) — cas communs
 * `core/parity/accounts/rail.cases.json`. Ce que chaque geste ÉCRIT se compare
 * à l'octet près : la LG et les apps d'avant relisent ces clés.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { RAIL_STORAGE_KEY } from "./railPinning";
import { createProfileRailStore } from "./railProfileStore";
import {
  RAIL_LIBRARIES_STORAGE_KEY, RAIL_PROFILES_STORAGE_KEY, parseDeviceRail, parseLibraryCounts, parseProfileRails,
  serializeProfileRails, type RailLayout,
} from "./railProfiles";
import {
  decideRailSetup, isRailSetupPending, railLayoutFromSetup, railSetupTargetIds, settleRailSetup,
  type RailSetupChoice, type RailSetupInput, type RailSetupLatch, type RailSetupProfile,
} from "./railSetup";

type Step =
  | { do: "toggle"; entryKey: string }
  | { do: "showAll" }
  | { do: "setOrder"; order: string[] }
  | { do: "resetOrder" }
  | { do: "completeSetup"; userId: string; layout: RailLayout }
  | { do: "skipSetup"; userId: string }
  | { do: "reopenSetup"; userId: string }
  | { do: "applyLayoutTo"; from: string; to: string[] }
  | { do: "noteLibraryCount"; userId: string; count: number }
  | { do: "identity"; identity: string | null };
interface Stored { profiles: string | null; device: string | null; libraries: string | null }
type Op =
  | ({ op: "parse" } & Stored)
  | { op: "store"; initial: Stored; identity: string | null; steps: Step[] }
  | { op: "decide"; previous: RailSetupLatch | null; input: RailSetupInput }
  | { op: "pending"; setupDone: boolean; lastLibraryCount: number | null }
  | { op: "layoutFromSetup"; current: RailLayout; catalogKeys: string[]; choice: RailSetupChoice }
  | { op: "targets"; profiles: RailSetupProfile[] | null; identity: string | null };

const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });
const NOTHING: Stored = { profiles: null, device: null, libraries: null };
const LEA = "0f8fad5bd9cb469fa16570867728950e";
const TOM = "7c9e6679742540de944be07fc1f90ae7";

const RAW_PROFILES = [
  null, "", "pas du json", "[]", "null", "3", "{}",
  JSON.stringify({ [LEA]: { masquees: ["library:a"], order: ["library:b", "library:a"], setupDone: true }, [TOM]: { masquees: [] } }),
  JSON.stringify({ [TOM]: { masquees: "x", order: [1, "library:a", null], setupDone: "true" }, "": { masquees: ["perdu"] }, autre: null, liste: ["a"], nombre: 4 }),
  `{"b":{"masquees":["x"]},"10":{"masquees":[]},"2":{"masquees":[],"setupDone":true},"b":{"masquees":["y"],"order":["z"]}}`,
  JSON.stringify({ "é\"\n": { masquees: ["a b", "c\\d"], order: [], setupDone: true } }),
];
const RAW_DEVICES = [null, "", "{", "[]", JSON.stringify({ masquees: ["forYou"] }), JSON.stringify({ masquees: ["a", 2], order: ["b", "a"] }), JSON.stringify({ order: "x" })];
const RAW_LIBRARIES = [null, "x", "[]", JSON.stringify({ [LEA]: 3, [TOM]: 0, a: -1, b: 1.5, c: "2", "": 4, "7": 2 })];
RAW_PROFILES.forEach((profiles, i) => add(`lecture — profils ${i}`, { op: "parse", ...NOTHING, profiles }));
RAW_DEVICES.forEach((device, i) => add(`lecture — appareil ${i}`, { op: "parse", ...NOTHING, device }));
RAW_LIBRARIES.forEach((libraries, i) => add(`lecture — bibliothèques ${i}`, { op: "parse", ...NOTHING, libraries }));

const layout: RailLayout = { masquees: ["library:c"], order: ["library:b", "library:a", "library:c"] };
const EVERY_STEP: Step[] = [
  { do: "toggle", entryKey: "favorites" }, { do: "toggle", entryKey: "library:a" }, { do: "toggle", entryKey: "favorites" },
  { do: "setOrder", order: ["library:b", "library:a"] }, { do: "setOrder", order: ["library:b", "library:a"] }, { do: "showAll" }, { do: "showAll" },
  { do: "noteLibraryCount", userId: LEA, count: 3 }, { do: "noteLibraryCount", userId: LEA, count: 3 }, { do: "noteLibraryCount", userId: TOM, count: -1 },
  { do: "noteLibraryCount", userId: TOM, count: 1.5 }, { do: "noteLibraryCount", userId: "", count: 2 },
  { do: "skipSetup", userId: LEA }, { do: "skipSetup", userId: LEA }, { do: "completeSetup", userId: TOM, layout }, { do: "completeSetup", userId: "", layout },
  { do: "applyLayoutTo", from: TOM, to: [LEA, TOM, "", "9", "nouveau"] }, { do: "applyLayoutTo", from: TOM, to: [TOM] }, { do: "applyLayoutTo", from: "", to: [LEA] },
  { do: "reopenSetup", userId: LEA }, { do: "reopenSetup", userId: LEA }, { do: "reopenSetup", userId: "inconnu" },
  { do: "identity", identity: TOM }, { do: "resetOrder" }, { do: "resetOrder" }, { do: "toggle", entryKey: "library:c" },
  { do: "identity", identity: null }, { do: "toggle", entryKey: "forYou" }, { do: "setOrder", order: ["a", "b"] }, { do: "resetOrder" },
  { do: "identity", identity: "" }, { do: "showAll" }, { do: "identity", identity: "nouveau" }, { do: "toggle", entryKey: "x" },
];
for (const [name, initial] of [
  ["rien de stocké", NOTHING],
  ["une disposition d'appareil héritée", { ...NOTHING, device: RAW_DEVICES[5] }],
  ["des profils et des nombres déjà là", { profiles: RAW_PROFILES[7], device: RAW_DEVICES[4], libraries: RAW_LIBRARIES[3] }],
  ["un stockage abîmé", { profiles: RAW_PROFILES[8], device: "{", libraries: "x" }],
] as const) {
  for (const identity of [LEA, null]) add(`magasin — ${name}, identité ${identity ? "Léa" : "aucune"}`, { op: "store", initial, identity, steps: EVERY_STEP });
}

const LATCHES: (RailSetupLatch | null)[] = [null, { identity: LEA, status: "wait" }, { identity: LEA, status: "show" }, { identity: LEA, status: "skip" }, { identity: TOM, status: "show" }, { identity: null, status: "skip" }];
for (const identity of [LEA, null, ""]) {
  for (const setupDone of [true, false]) {
    for (const libraries of [null, "failed", 1, 2] as const) {
      for (const online of [true, false]) {
        for (const waitedMs of [undefined, 4999, 5000]) {
          const input: RailSetupInput = { identity, setupDone, libraries, online, ...(waitedMs !== undefined && { waitedMs }) };
          const previous = LATCHES[INPUTS.length % LATCHES.length];
          add(`décision — cas ${INPUTS.length}`, { op: "decide", previous, input });
        }
      }
    }
  }
}
for (const setupDone of [true, false]) for (const lastLibraryCount of [null, 0, 1, 2, 5]) add(`à proposer — ${setupDone}, ${lastLibraryCount}`, { op: "pending", setupDone, lastLibraryCount });

const CATALOG = ["forYou", "library:a", "watchlist", "library:b", "library:c", "favorites"];
const CHOICES: RailSetupChoice[] = [
  { offered: ["library:a", "library:b", "library:c"], pinned: ["library:c", "library:a"] },
  { offered: ["library:a", "library:b", "library:c"], pinned: [] },
  { offered: ["library:a", "library:b", "library:c"], pinned: ["library:b", "library:b", "inconnue", "library:a", "library:c"] },
  { offered: ["library:b", "library:d", "library:b"], pinned: ["library:d"] },
  { offered: [], pinned: ["library:a"] },
];
const CURRENTS: RailLayout[] = [{ masquees: [], order: [] }, { masquees: ["favorites", "library:a", "favorites"], order: ["library:c", "forYou"] }];
CURRENTS.forEach((current, i) => CHOICES.forEach((choice, j) => {
  add(`disposition du choix — avant ${i}, choix ${j}`, { op: "layoutFromSetup", current, catalogKeys: CATALOG, choice });
  add(`disposition du choix — avant ${i}, choix ${j}, catalogue vide`, { op: "layoutFromSetup", current, catalogKeys: [], choice });
}));

const FAMILY: RailSetupProfile[] = [{ userId: LEA, kind: "owner" }, { userId: TOM, kind: "member" }, { userId: "invite", kind: "guest" }, { userId: "", kind: "guest" }];
for (const identity of [LEA, TOM, "invite", "ailleurs", "", null]) add(`cibles — ${identity}`, { op: "targets", profiles: FAMILY, identity });
add("cibles — pas de famille", { op: "targets", profiles: null, identity: LEA });
add("cibles — le propriétaire seul", { op: "targets", profiles: [FAMILY[0]], identity: LEA });

function run(input: Op): unknown {
  switch (input.op) {
    case "parse": {
      const rails = parseProfileRails(input.profiles);
      return { rails: Object.entries(rails), written: serializeProfileRails(rails), device: parseDeviceRail(input.device), counts: Object.entries(parseLibraryCounts(input.libraries)) };
    }
    case "store": {
      const kept = new Map<string, string>();
      if (input.initial.profiles !== null) kept.set(RAIL_PROFILES_STORAGE_KEY, input.initial.profiles);
      if (input.initial.device !== null) kept.set(RAIL_STORAGE_KEY, input.initial.device);
      if (input.initial.libraries !== null) kept.set(RAIL_LIBRARIES_STORAGE_KEY, input.initial.libraries);
      let identity = input.identity;
      const store = createProfileRailStore({ getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => void kept.set(key, value) }, () => identity);
      // Ce que chaque geste ÉCRIT : les seules clés dont le texte a changé depuis le geste d'avant.
      let before = new Map(kept);
      const seen = () => {
        const written = [...kept].filter(([key, value]) => before.get(key) !== value).map(([key, value]) => ({ key, value }));
        before = new Map(kept);
        return { active: store.readSnapshot(), written, libraryCount: identity ? store.readLibraryCount(identity) : null };
      };
      return [seen(), ...input.steps.map((step) => {
        switch (step.do) {
          case "toggle": store.toggle(step.entryKey); break;
          case "showAll": store.showAll(); break;
          case "setOrder": store.setOrder(step.order); break;
          case "resetOrder": store.resetOrder(); break;
          case "completeSetup": store.completeSetup(step.userId, step.layout); break;
          case "skipSetup": store.skipSetup(step.userId); break;
          case "reopenSetup": store.reopenSetup(step.userId); break;
          case "applyLayoutTo": store.applyLayoutTo(step.from, step.to); break;
          case "noteLibraryCount": store.noteLibraryCount(step.userId, step.count); break;
          case "identity": identity = step.identity; store.syncIdentity(); break;
        }
        return seen();
      })];
    }
    case "decide": return { status: decideRailSetup(input.input), latch: settleRailSetup(input.previous, input.input) };
    case "pending": return isRailSetupPending(input);
    case "layoutFromSetup": return railLayoutFromSetup(input.current, input.catalogKeys, input.choice);
    case "targets": return railSetupTargetIds(input.profiles, input.identity);
  }
}

describe("rail par profil — parité", () => {
  parityCases("accounts/rail.cases.json", INPUTS, run);
});
