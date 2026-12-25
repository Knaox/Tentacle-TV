/**
 * Parité des vignettes (trickplay) avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/trickplay/`) : les mêmes entrées,
 * les mêmes réponses — cas communs `core/parity/playback/trickplay.*`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { TrickplayInfo, TrickplayManifest } from "../types/media";
import { getTrickplayTile, getTrickplayTileCount, pickBestTrickplayWidth, resolveResumeSprite } from "./trickplay";

const INFO: TrickplayInfo = {
  Width: 320, Height: 180, TileWidth: 10, TileHeight: 10, ThumbnailCount: 720, Interval: 10_000, Bandwidth: 500_000,
};
const info = (over: Partial<TrickplayInfo>): TrickplayInfo => ({ ...INFO, ...over });

// ── La tuile d'une position ──────────────────────────────────────────────

interface TileInput {
  positionMs: number;
  info: TrickplayInfo;
}

const POSITIONS = [
  0, 1, 9_999, 10_000, 35_000, 125_000, 999_999, 1_000_000, 7_190_000, 7_199_999, 7_200_000, 86_400_000,
  -500, -0.5, 0.5, 9_999.999, 12_345.678, 1e12,
];
const INFOS: Array<[string, TrickplayInfo]> = [
  ["10 × 10, 10 s", INFO],
  ["5 × 5, 5 s", info({ TileWidth: 5, TileHeight: 5, Interval: 5_000, Width: 160, Height: 90, ThumbnailCount: 1_440 })],
  ["une vignette par planche", info({ TileWidth: 1, TileHeight: 1 })],
  ["planche large 10 × 1", info({ TileWidth: 10, TileHeight: 1 })],
  ["planche haute 1 × 10", info({ TileWidth: 1, TileHeight: 10 })],
  ["intervalle fractionnaire", info({ Interval: 1_000.5 })],
  ["intervalle nul", info({ Interval: 0 })],
  ["intervalle négatif", info({ Interval: -10_000 })],
  ["largeur de planche nulle", info({ TileWidth: 0 })],
  ["hauteur de planche nulle", info({ TileHeight: 0 })],
  ["aucune vignette", info({ ThumbnailCount: 0 })],
  ["101 vignettes", info({ ThumbnailCount: 101 })],
  ["100 vignettes", info({ ThumbnailCount: 100 })],
  ["planche fractionnaire", info({ TileWidth: 2.5, TileHeight: 4 })],
];

const TILE_INPUTS: ParityInput<TileInput>[] = [];
for (const [label, entry] of INFOS) {
  for (const positionMs of POSITIONS) {
    TILE_INPUTS.push({ name: `${label}, position ${positionMs} ms`, input: { positionMs, info: entry } });
  }
}

// ── La largeur à prendre, la vignette d'une reprise ──────────────────────

interface SelectionInput {
  manifest: TrickplayManifest | null;
  mediaSourceId: string | null;
  preferred: number | null;
  positionTicks: number;
}

const widths = (...list: number[]): Record<string, TrickplayInfo> =>
  Object.fromEntries(list.map((width) => [String(width), info({ Width: width, Height: Math.round((width * 9) / 16) })]));

const SRC_A = "a1b2c3d4e5f60718293a4b5c6d7e8f90";
const SRC_B = "0f9e8d7c6b5a41327f6e5d4c3b2a1908";

const MANIFESTS: Array<[string, TrickplayManifest | null]> = [
  ["absent", null],
  ["vide", {}],
  ["160, 320, 480", { [SRC_A]: widths(160, 320, 480) }],
  ["240, 480 (sans 320)", { [SRC_A]: widths(240, 480) }],
  ["240, 400 (à égale distance de 320)", { [SRC_A]: widths(400, 240) }],
  ["une seule largeur", { [SRC_A]: widths(1920) }],
  ["deux sources", { [SRC_A]: widths(320), [SRC_B]: widths(160, 480) }],
  ["deux sources, la seconde d'abord", { [SRC_B]: widths(160, 480), [SRC_A]: widths(320) }],
  ["sources numérotées (« 10 », « 2 », « zz »)", { zz: widths(480), "10": widths(160), "2": widths(320) }],
  ["source sans largeur", { [SRC_A]: {} }],
  ["largeurs illisibles", { [SRC_A]: { abc: INFO, "": INFO, "-320": INFO, "0": INFO, Infinity: INFO } }],
  ["clé « 320.0 » : relue 320, introuvable", { [SRC_A]: { "320.0": INFO } }],
  ["clé « 0x140 » : relue 320, introuvable", { [SRC_A]: { "0x140": INFO, "160": info({ Width: 160 }) } }],
  ["clé « 0320 » à côté de « 320 »", { [SRC_A]: { "0320": info({ Width: 1 }), "320": INFO } }],
  ["clé entourée de blancs", { [SRC_A]: { " 480 ": info({ Width: 480 }), "160": info({ Width: 160 }) } }],
  ["clé « 1e3 » à côté de « 1000 »", { [SRC_A]: { "1e3": info({ Width: 2 }), "1000": info({ Width: 1_000 }) } }],
  ["clés mêlées : noms et indices", { [SRC_A]: { b: INFO, "480": info({ Width: 480 }), a: INFO, "160": info({ Width: 160 }) } }],
  ["au-delà des indices de tableau", { [SRC_A]: { "4294967295": info({ Width: 9 }), "4294967294": info({ Width: 8 }) } }],
  ["intervalle nul", { [SRC_A]: { "320": info({ Interval: 0 }) } }],
  ["largeur de vignette nulle", { [SRC_A]: { "320": info({ Width: 0 }) } }],
  ["hauteur de vignette nulle", { [SRC_A]: { "320": info({ Height: 0 }) } }],
  ["aucune vignette", { [SRC_A]: { "320": info({ ThumbnailCount: 0 }) } }],
  ["une seule vignette", { [SRC_A]: { "320": info({ ThumbnailCount: 1 }) } }],
  ["planche de largeur nulle", { [SRC_A]: { "320": info({ TileWidth: 0 }) } }],
  ["sans débit déclaré", { [SRC_A]: { "320": { Width: 320, Height: 180, TileWidth: 10, TileHeight: 10, ThumbnailCount: 720, Interval: 10_000 } as TrickplayInfo } }],
];
const SOURCES: Array<string | null> = [null, SRC_A, SRC_B, "", "inconnue", "2", "zz"];
const PREFERRED: Array<number | null> = [null, 320, 100, 400, 1_000, 0, -5, 320.5];
const TICKS = [0, -1, 1, 600_000_000, 18_260_000_000, 71_900_000_000, 71_990_000_000, 72_000_000_000, 90_000_000_000, 12_345_678_901];

const SELECTION_INPUTS: ParityInput<SelectionInput>[] = [];
for (const [label, manifest] of MANIFESTS) {
  for (const mediaSourceId of SOURCES) {
    const index = SELECTION_INPUTS.length;
    const preferred = PREFERRED[index % PREFERRED.length];
    const positionTicks = TICKS[index % TICKS.length];
    SELECTION_INPUTS.push({
      name: `${label} — source ${JSON.stringify(mediaSourceId)}, visée ${preferred}, reprise ${positionTicks}`,
      input: { manifest, mediaSourceId, preferred, positionTicks },
    });
  }
}
// Chaque largeur visée et chaque position, sur le manifeste ordinaire.
for (const preferred of PREFERRED) {
  for (const positionTicks of TICKS) {
    SELECTION_INPUTS.push({
      name: `160, 320, 480 — visée ${preferred}, reprise ${positionTicks}`,
      input: { manifest: { [SRC_A]: widths(160, 320, 480) }, mediaSourceId: null, preferred, positionTicks },
    });
  }
}

describe("vignettes — parité", () => {
  parityCases("playback/trickplay.tile.cases.json", TILE_INPUTS, (input) => ({
    tile: getTrickplayTile(input.positionMs, input.info),
    tileCount: getTrickplayTileCount(input.info),
  }));

  parityCases("playback/trickplay.selection.cases.json", SELECTION_INPUTS, (input) => ({
    sourceKeys: input.manifest ? Object.keys(input.manifest) : null,
    selection: pickBestTrickplayWidth(input.manifest, input.mediaSourceId ?? undefined, input.preferred ?? undefined),
    sprite: resolveResumeSprite(input.manifest, input.positionTicks, input.mediaSourceId ?? undefined),
  }));
});
