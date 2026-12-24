/**
 * Parité de la fiche du lecteur quand Tentacle ne répond plus avec le cœur
 * Rust (`core/crates/tentacle-core/src/playback/recovery/item_fallback.rs`) —
 * cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import type { MediaItem } from "@tentacle-tv/shared";
import { isPlayableItem, itemFallbackPlan, needsItemFallback } from "./playerItemFallback";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  /** Absente : `undefined` pour la règle. */
  cached?: MediaItem | null;
  directAvailable: boolean;
  hasServerItem: boolean;
  serverFailed: boolean;
  tentacleSilent: boolean | null;
}

const item = (over: object = {}): MediaItem => ({ Id: "lovely", Name: "Lovely Bones", Type: "Movie", ...over }) as MediaItem;
const withSource = (streams: Array<{ Type?: string | null }>): MediaItem => item({ MediaSources: [{ Id: "src", Container: "mkv", MediaStreams: streams }] });

/** La fiche en cache : absente, nulle, sans source, sans pistes, sans image, jouable — et les bords. */
const CACHED: Array<MediaItem | null | undefined> = [
  undefined,
  null,
  item(),
  item({ MediaSources: null }),
  item({ MediaSources: [] }),
  item({ MediaSources: [{ Id: "src" }] }),
  item({ MediaSources: [{ Id: "src", MediaStreams: null }] }),
  withSource([]),
  withSource([{ Type: "Audio" }]),
  withSource([{ Type: "Video" }]),
  withSource([{ Type: "Audio" }, { Type: "Subtitle" }, { Type: "Video" }]),
  withSource([{ Type: "video" }]),
  withSource([{ Type: "EmbeddedImage" }, {}, { Type: null }]),
  // Seule la PREMIÈRE source compte.
  item({ MediaSources: [{ Id: "a", MediaStreams: [{ Type: "Audio" }] }, { Id: "b", MediaStreams: [{ Type: "Video" }] }] }),
  item({ MediaSources: [{ Id: "a", MediaStreams: [{ Type: "Video" }] }, { Id: "b" }] }),
];
const BOOLS = [false, true];

const INPUTS: Array<{ name: string; input: Input }> = [];
CACHED.forEach((cached, cachedIndex) => {
  for (const directAvailable of BOOLS) {
    for (const tentacleSilent of [null, false, true]) {
      const index = INPUTS.length;
      const input: Input = { directAvailable, hasServerItem: index % 4 === 3, serverFailed: index % 2 === 1, tentacleSilent };
      if (cached !== undefined) input.cached = cached;
      INPUTS.push({
        name: `fiche en cache n° ${cachedIndex}, direct ${directAvailable}, Tentacle muet ${tentacleSilent}, fiche du serveur ${input.hasServerItem}, échec ${input.serverFailed}`,
        input,
      });
    }
  }
});

describe("fiche du lecteur quand Tentacle ne répond plus — parité", () => {
  parityCases("playback/recovery.itemFallback.cases.json", INPUTS, (input) => ({
    playable: isPlayableItem(input.cached),
    needs: needsItemFallback(input),
    plan: itemFallbackPlan({ cached: input.cached, directAvailable: input.directAvailable }),
  }));
});
