/**
 * Parité de l'ORDRE d'une liste, des DROITS et des CLÉS de titre d'Octave avec
 * le cœur Rust (`core/crates/tentacle-core/src/octave/lists/list_order.rs`,
 * `rights.rs`, `keys.rs`) — cas communs `core/parity/octave/list-prefs.cases.json`,
 * `list-custom.cases.json`, `rights.cases.json` et `keys.cases.json`.
 *
 * Le tri par texte (`sortListItems`) et `listAlias` ne sont pas portés
 * (`Intl.Collator`, normalisation Unicode) : pas de cas pour eux ici.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { seededRandom } from "../octave/octaveParityKit.parity.test";
import { normalizeMbid, parseTrackKey } from "./musicKeys";
import {
  applyCustomOrder, customEntriesOf, defaultDirection, defaultListPrefs, parseListKey, parseListPrefs, MUSIC_LIST_SORT_KEYS,
  type MusicCustomEntry, type MusicListKey, type MusicListNewcomers, type MusicListSortKey, type MusicListSubject,
} from "./musicListOrder";
import { MUSIC_RIGHTS_BEFORE, readMusicRights } from "./musicRights";

const ID = "0123456789abcdef0123456789ABCDEF";
const PREFS: ParityInput<{ key: unknown; value: unknown }>[] = [
  { name: "likés, préférence entière", input: { key: "liked", value: { sort: "title", direction: "desc", custom: [{ k: "jf:a" }, { k: "ext:x:1", r: "rec" }] } } },
  { name: "playlist, identifiant en majuscules et à tirets", input: { key: `playlist:${ID.slice(0, 8)}-${ID.slice(8, 12)}-${ID.slice(12, 16)}-${ID.slice(16, 20)}-${ID.slice(20)}`, value: { sort: "custom", direction: "asc", custom: null } } },
  { name: "playlist, 32 caractères", input: { key: `playlist:${ID}`, value: { sort: "plays", direction: "asc" } } },
  { name: "identifiant trop court", input: { key: "playlist:abc", value: null } },
  { name: "identifiant de 37 caractères", input: { key: `playlist:${ID}-abcd`, value: undefined } },
  { name: "identifiant avec un caractère hors hexadécimal", input: { key: `playlist:${ID.slice(0, 31)}g`, value: {} } },
  { name: "clé inconnue", input: { key: "albums", value: { sort: "title", direction: "asc" } } },
  { name: "clé qui n'est pas un texte", input: { key: 12, value: "title" } },
  { name: "tri inconnu", input: { key: "liked", value: { sort: "random", direction: "asc" } } },
  { name: "sens inconnu", input: { key: "liked", value: { sort: "title", direction: "up" } } },
  { name: "ordre qui n'est pas une liste", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: "a,b" } } },
  { name: "entrée sans clé", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ r: "x" }] } } },
  { name: "entrée à clé vide", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ k: "" }] } } },
  { name: "entrée nulle", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [null] } } },
  { name: "entrée qui est un texte", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: ["jf:a"] } } },
  { name: "clé de 300 caractères (comptés à la manière de JavaScript)", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ k: "𝄞".repeat(150) }] } } },
  { name: "clé de 302 unités", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ k: "𝄞".repeat(151) }] } } },
  { name: "identité de 64 caractères", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ k: "a", r: "é".repeat(64) }] } } },
  { name: "identité de 65 caractères", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ k: "a", r: "é".repeat(65) }] } } },
  { name: "identité nulle", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ k: "a", r: null }] } } },
  { name: "identité qui n'est pas un texte", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [{ k: "a", r: 4 }] } } },
  { name: "ordre vide", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: [] } } },
  { name: "une liste au lieu d'un objet", input: { key: "liked", value: [{ sort: "title" }] } },
  { name: "ordre au-delà de la borne", input: { key: "liked", value: { sort: "custom", direction: "asc", custom: { tooMany: 10_001 } } } },
];

interface CustomInput { subjects: { key: string; recording: string | null }[]; custom: MusicCustomEntry[] | null; newcomers: MusicListNewcomers; pending: boolean[] }

function customCases(): ParityInput<CustomInput>[] {
  const out: ParityInput<CustomInput>[] = [
    { name: "jamais réordonnée", input: { subjects: [{ key: "a", recording: null }, { key: "b", recording: "r" }], custom: null, newcomers: "after", pending: [false, true] } },
    { name: "ordre vide", input: { subjects: [{ key: "a", recording: null }], custom: [], newcomers: "end", pending: [true] } },
    { name: "un titre devenu bibliothèque reprend la place de son attente", input: { subjects: [{ key: "jf:new", recording: "rec1" }, { key: "a", recording: null }, { key: "b", recording: null }], custom: [{ k: "b" }, { k: "ext:p:1", r: "rec1" }, { k: "a" }], newcomers: "after", pending: [false, false, false] } },
    { name: "l'attente est encore là : pas d'héritage", input: { subjects: [{ key: "jf:new", recording: "rec1" }, { key: "ext:p:1", recording: "rec1" }], custom: [{ k: "ext:p:1", r: "rec1" }], newcomers: "after", pending: [false, true] } },
    { name: "inconnus aux bords (playlist partagée) : en tête sans prédécesseur, au bout sinon", input: { subjects: [{ key: "n1", recording: null }, { key: "a", recording: null }, { key: "n2", recording: null }, { key: "b", recording: null }], custom: [{ k: "b" }, { k: "a" }], newcomers: "end", pending: [] } },
    { name: "un titre en double : la seconde occurrence est un inconnu", input: { subjects: [{ key: "a", recording: null }, { key: "a", recording: null }, { key: "b", recording: "" }], custom: [{ k: "b" }, { k: "a" }, { k: "a" }], newcomers: "after", pending: [true, true, true] } },
  ];
  for (let seed = 1; seed <= 120; seed += 1) {
    const rand = seededRandom(seed * 31_337);
    const size = [0, 1, 2, 4, 7, 12, 25, 60][seed % 8] as number;
    const subjects = Array.from({ length: size }, (_, i) => ({ key: rand() < 0.08 && i > 0 ? `k${i - 1}` : `k${i}`, recording: rand() < 0.3 ? `rec${Math.floor(rand() * 6)}` : null }));
    const pool = [...subjects.map((s) => s.key), "gone1", "gone2", "gone3"];
    const custom: MusicCustomEntry[] = [];
    for (const key of pool) if (rand() < 0.7) custom.splice(Math.floor(rand() * (custom.length + 1)), 0, rand() < 0.3 ? { k: key, r: `rec${Math.floor(rand() * 6)}` } : { k: key });
    out.push({ name: `ordre tiré n° ${seed} — ${size} titres`, input: { subjects, custom: seed % 9 === 0 ? null : custom, newcomers: seed % 2 ? "after" : "end", pending: subjects.map(() => rand() < 0.4) } });
  }
  return out;
}

const subject = (s: { key: string; recording: string | null }): MusicListSubject => ({ key: s.key, title: "", artist: "", album: "", disc: null, track: null, durationMs: null, year: null, recording: s.recording, stats: null });

const RIGHTS: ParityInput<unknown>[] = [
  { name: "droits entiers", input: { acquire: true, dailyLimit: 20, remainingToday: 3, keepOffline: true, resetsAt: 1_800_000_000_000 } },
  { name: "sans limite", input: { acquire: true, dailyLimit: 0, remainingToday: null, keepOffline: false, resetsAt: null } },
  { name: "remise à zéro négative", input: { acquire: false, dailyLimit: 0, remainingToday: null, keepOffline: false, resetsAt: -4 } },
  { name: "remise à zéro en texte", input: { acquire: false, dailyLimit: 0, remainingToday: null, keepOffline: false, resetsAt: "demain" } },
  { name: "remise à zéro à virgule", input: { acquire: false, dailyLimit: 1, remainingToday: 0, keepOffline: false, resetsAt: 12.5 } },
  { name: "limite au plafond", input: { acquire: true, dailyLimit: 100_000, remainingToday: 100_000, keepOffline: true } },
  { name: "limite au-delà du plafond", input: { acquire: true, dailyLimit: 100_001, remainingToday: null, keepOffline: true } },
  { name: "limite négative", input: { acquire: true, dailyLimit: -1, remainingToday: null, keepOffline: true } },
  { name: "limite à virgule", input: { acquire: true, dailyLimit: 2.5, remainingToday: null, keepOffline: true } },
  { name: "reste absent", input: { acquire: true, dailyLimit: 5, keepOffline: true } },
  { name: "reste en texte", input: { acquire: true, dailyLimit: 5, remainingToday: "3", keepOffline: true } },
  { name: "reste au-delà du plafond", input: { acquire: true, dailyLimit: 5, remainingToday: 100_001, keepOffline: true } },
  { name: "acquire qui n'est pas un booléen", input: { acquire: 1, dailyLimit: 5, remainingToday: null, keepOffline: true } },
  { name: "keepOffline absent", input: { acquire: true, dailyLimit: 5, remainingToday: null } },
  { name: "pas de réponse", input: null },
  { name: "un texte", input: "rights" },
  { name: "une liste", input: [{ acquire: true }] },
  { name: "un objet vide", input: {} },
];

const KEYS: ParityInput<unknown>[] = [
  "jf:abc-123", "jf:", `jf:${"a".repeat(64)}`, `jf:${"a".repeat(65)}`, "jf:a b", "jf:é", "JF:abc", "ext:sillon:yt:abc_DEF-1~2.3@4", "ext:sillon:", "ext::id", "ext:sillon", "ext:Sillon:id",
  "ext:-sillon:id", "ext:s-1:id", `ext:${"p".repeat(64)}:id`, `ext:${"p".repeat(65)}:id`, `ext:p:${"i".repeat(200)}`, `ext:p:${"i".repeat(201)}`, "ext:p:a b", "ext:p:a/b", "ext:p:a:b:c", "",
  "other", " jf:abc", "jf:abc\n", "3F2504E0-4F89-11D3-9A0C-0305E82C3301", "  3f2504e0-4f89-11d3-9a0c-0305e82c3301\n", "3f2504e04f8911d39a0c0305e82c3301", "3f2504e0-4f89-11d3-9a0c-0305e82c330g",
  "3f2504e0-4f89-11d3-9a0c-0305e82c33011", "﻿3f2504e0-4f89-11d3-9a0c-0305e82c3301", 42, null, ["jf:a"],
].map((input) => ({ name: `clé ou MBID « ${typeof input === "string" ? input.slice(0, 40).replace(/\s/g, "␠") : JSON.stringify(input)} »`, input }));

describe("ordre d'une liste, droits et clés d'Octave — parité", () => {
  parityCases("octave/list-prefs.cases.json", PREFS, (input) => {
    const key = parseListKey(input.key);
    const value = (input.value as { custom?: { tooMany?: number } } | null)?.custom?.tooMany
      ? { ...(input.value as object), custom: Array.from({ length: 10_001 }, (_, i) => ({ k: `k${i}` })) }
      : input.value;
    return {
      key,
      defaults: key ? defaultListPrefs(key as MusicListKey) : null,
      parsed: parseListPrefs(value),
      directions: MUSIC_LIST_SORT_KEYS.map((sort: MusicListSortKey) => defaultDirection(sort)),
    };
  });

  parityCases("octave/list-custom.cases.json", customCases(), (input) => {
    const natural = input.subjects.map((s, index) => ({ index, subject: subject(s) }));
    return {
      order: applyCustomOrder(natural, (item) => item.subject, input.custom, input.newcomers).map((item) => item.index),
      entries: customEntriesOf(natural.map((n) => n.subject), (s) => input.pending[natural.findIndex((n) => n.subject === s)] === true),
    };
  });

  parityCases("octave/rights.cases.json", RIGHTS, (input) => {
    const rights = readMusicRights(input);
    return { rights, effective: rights ?? MUSIC_RIGHTS_BEFORE };
  });

  parityCases("octave/keys.cases.json", KEYS, (input) => ({ parsed: typeof input === "string" ? parseTrackKey(input) : null, mbid: normalizeMbid(input) }));
});
