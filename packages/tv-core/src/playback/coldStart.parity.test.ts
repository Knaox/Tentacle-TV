/**
 * Parité de la relance à froid avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/cold_start.rs`) — cas
 * communs `core/parity/playback/tracking.coldStart.*`.
 */
import { describe } from "vitest";
import {
  COLD_START_FRESH_MS, PLAYBACK_MARKER_KEY,
  clearPlaybackMarker, coldStartDetailId, coldStartLanding, readPlaybackMarker, writePlaybackMarker,
  type MarkerStorage, type PlaybackMarker, type PlaybackOwner,
} from "./coldStart";

import { parityCases } from "@tentacle-tv/core/parity";

const ME: PlaybackOwner = { userId: "u1", deviceId: "tv1" };
const NOW = 1_794_500_000_000;

/** Un marqueur dans l'ordre où le lecteur l'écrit : la série et la position à la fin, si elles sont là. */
function marker(over: Partial<PlaybackMarker> = {}): PlaybackMarker {
  const { seriesId, positionSeconds, ...rest } = over;
  return {
    itemId: "film", owner: ME, phase: "playing", at: NOW - 60_000, playerId: "p1", ...rest,
    ...(seriesId !== undefined && { seriesId }),
    ...(positionSeconds !== undefined && { positionSeconds }),
  };
}

// ── Où atterrir, et quelle fiche ouvrir ──────────────────────────────────

type Item = { Type?: string | null; SeriesId?: string | null } | null;
interface LandingInput {
  marker: PlaybackMarker | null;
  now: number;
  owner: PlaybackOwner | null;
  items: Item[];
}

const MARKERS: Array<[string, PlaybackMarker | null]> = [
  ["aucun marqueur", null],
  ["un film à l'écran", marker()],
  ["un film quitté", marker({ phase: "background", positionSeconds: 106.4 })],
  ["un épisode et sa série", marker({ itemId: "s1e5", seriesId: "serie" })],
  ["une série vide", marker({ itemId: "s1e5", seriesId: "" })],
  ["à trois heures pile", marker({ phase: "background", at: NOW - COLD_START_FRESH_MS })],
  ["passé trois heures", marker({ phase: "background", at: NOW - COLD_START_FRESH_MS - 1 })],
  ["une minute dans le futur", marker({ at: NOW + 60_000 })],
  ["plus d'une minute dans le futur", marker({ at: NOW + 60_001 })],
  ["cinq minutes dans le futur", marker({ at: NOW + 5 * 60_000 })],
  ["d'un autre compte", marker({ owner: { userId: "u2", deviceId: "tv1" } })],
  ["d'un autre appareil", marker({ owner: { userId: "u1", deviceId: "tv2" }, seriesId: "serie" })],
];
const OWNERS: Array<PlaybackOwner | null> = [ME, null, { userId: "u2", deviceId: "tv1" }, { userId: "u1", deviceId: "tv2" }];
const ITEMS: Item[] = [
  null, {}, { Type: "Movie" }, { Type: "Episode", SeriesId: "serie-relue" }, { Type: "Episode", SeriesId: null },
  { Type: "Episode", SeriesId: "" }, { Type: "Episode" }, { Type: "Series", SeriesId: "x" }, { Type: null, SeriesId: "x" },
];

const LANDING_INPUTS: Array<{ name: string; input: LandingInput }> = [];
for (const [label, entry] of MARKERS) {
  for (const owner of OWNERS) {
    LANDING_INPUTS.push({ name: `${label} — session ${JSON.stringify(owner)}`, input: { marker: entry, now: NOW, owner, items: ITEMS } });
  }
}
// L'horloge qui bouge autour d'un même marqueur.
for (const offset of [-COLD_START_FRESH_MS, -60_001, -60_000, 0, COLD_START_FRESH_MS, COLD_START_FRESH_MS + 0.5, COLD_START_FRESH_MS + 1, 86_400_000]) {
  LANDING_INPUTS.push({ name: `l'horloge à ${offset} ms du marqueur`, input: { marker: marker({ at: NOW }), now: NOW + offset, owner: ME, items: [null] } });
}

// Dans la fenêtre : la fiche, pour un film comme pour un épisode, à chaque âge du marqueur.
for (const [label, entry] of [
  ["film", marker()], ["épisode", marker({ itemId: "s1e5", seriesId: "serie" })],
  ["épisode quitté", marker({ itemId: "s2e1", seriesId: "autre-serie", phase: "background", positionSeconds: 1_826 })],
  ["épisode sans série", marker({ itemId: "s1e5", phase: "background" })],
] as const) {
  for (const age of [0, 1, 59_999, 3_600_000, COLD_START_FRESH_MS - 1, -1, -59_999]) {
    LANDING_INPUTS.push({ name: `${label}, marqueur vieux de ${age} ms`, input: { marker: { ...entry, at: NOW - age }, now: NOW, owner: ME, items: ITEMS } });
  }
}

// ── Le marqueur persistant : relire, écrire, retirer ─────────────────────

interface StoredInput {
  raw: string | null;
  playerIds: Array<string | null>;
}

const VALID = marker({ phase: "background", seriesId: "serie", positionSeconds: 106.4 });
const without = (key: string): string => {
  const copy: Record<string, unknown> = { ...VALID };
  delete copy[key];
  return JSON.stringify(copy);
};
const withValue = (key: string, value: unknown): string => JSON.stringify({ ...VALID, [key]: value });

const RAWS: Array<[string, string | null]> = [
  ["rien", null],
  ["un marqueur complet", JSON.stringify(VALID)],
  ["un marqueur sans série ni position", JSON.stringify(marker())],
  ["une position entière", JSON.stringify(marker({ positionSeconds: 1826 }))],
  ["une position nulle", JSON.stringify(marker({ positionSeconds: 0 }))],
  ["une série vide", JSON.stringify(marker({ seriesId: "" }))],
  ["les champs dans un autre ordre", JSON.stringify({ positionSeconds: 12.5, playerId: "p1", at: NOW, phase: "playing", owner: { deviceId: "tv1", userId: "u1" }, seriesId: "serie", itemId: "film" })],
  ["des champs en plus", JSON.stringify({ ...VALID, autre: true, owner: { ...ME, nom: "x" } })],
  ["pas du JSON", "{pas du json"],
  ["vide", ""],
  ["null", "null"],
  ["un tableau", "[]"],
  ["un nombre", "42"],
  ["un texte", "\"film\""],
  ["un objet vide", "{}"],
  ["incomplet", JSON.stringify({ itemId: "film", phase: "background" })],
  ...["itemId", "owner", "phase", "at", "playerId"].map((key): [string, string] => [`sans ${key}`, without(key)]),
  ["sans compte", JSON.stringify({ ...VALID, owner: { deviceId: "tv1" } })],
  ["sans appareil", JSON.stringify({ ...VALID, owner: { userId: "u1" } })],
  ["un compte qui n'est pas un texte", JSON.stringify({ ...VALID, owner: { userId: 1, deviceId: "tv1" } })],
  ["un propriétaire en texte", withValue("owner", "moi")],
  ["un propriétaire nul", withValue("owner", null)],
  ["un propriétaire en tableau", withValue("owner", ["u1", "tv1"])],
  ["un titre qui n'est pas un texte", withValue("itemId", 42)],
  ["une date en texte", withValue("at", "hier")],
  ["une date nulle", withValue("at", null)],
  ["un lecteur nul", withValue("playerId", null)],
  ["une position en texte", withValue("positionSeconds", "106")],
  ["une position nulle (null)", withValue("positionSeconds", null)],
  ["une position hors bornes", JSON.stringify(VALID).replace("106.4", "1e999")],
  ["une série en nombre", withValue("seriesId", 42)],
  ["une série nulle", withValue("seriesId", null)],
  ["une phase inconnue", withValue("phase", "paused")],
  ["une phase absente de la liste", withValue("phase", "Playing")],
];
const PLAYER_IDS: Array<string | null> = [null, "p1", "autre", ""];

describe("relance à froid — parité", () => {
  parityCases("playback/tracking.coldStart.landing.cases.json", LANDING_INPUTS, (input) => {
    const landing = coldStartLanding(input.marker, { now: input.now, owner: input.owner });
    return {
      landing,
      detailIds: landing.kind === "detail" ? input.items.map((item) => coldStartDetailId(landing, item)) : null,
    };
  });

  parityCases("playback/tracking.coldStart.marker.cases.json", RAWS.map(([name, raw]) => ({ name, input: { raw, playerIds: PLAYER_IDS } })), (input: StoredInput) => {
    const content = new Map<string, string>();
    let removed = false;
    const storage: MarkerStorage = {
      getItem: (key) => content.get(key) ?? null,
      setItem: (key, value) => void content.set(key, value),
      removeItem: (key) => {
        removed = true;
        content.delete(key);
      },
    };
    const put = (): void => {
      content.clear();
      if (input.raw !== null) content.set(PLAYBACK_MARKER_KEY, input.raw);
    };
    put();
    const read = readPlaybackMarker(storage);
    // Les champs connus seulement : ce qu'un marqueur relu porte d'autre ne sert à personne.
    const known = read && {
      itemId: read.itemId, owner: { userId: read.owner.userId, deviceId: read.owner.deviceId }, phase: read.phase, at: read.at,
      playerId: read.playerId, seriesId: read.seriesId, positionSeconds: read.positionSeconds,
    };
    let written: string | null = null;
    if (known) {
      writePlaybackMarker(storage, marker(known));
      written = content.get(PLAYBACK_MARKER_KEY) ?? null;
    }
    const cleared = input.playerIds.map((playerId) => {
      put();
      removed = false;
      clearPlaybackMarker(storage, playerId ?? undefined);
      return removed;
    });
    return { marker: known, written, cleared };
  });

  parityCases("playback/tracking.coldStart.constants.cases.json", [{ name: "les constantes de la relance", input: null }], () => ({
    key: PLAYBACK_MARKER_KEY, freshMs: COLD_START_FRESH_MS,
  }));
});
