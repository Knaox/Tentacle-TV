/**
 * Parité de l'URL d'une planche trickplay avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/trickplay/url.rs`) : les mêmes
 * entrées, la même URL — cas communs `core/parity/playback/trickplay.url`.
 */
import { describe } from "vitest";
import { buildTrickplayTileUrl } from "./trickplayUrl";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  baseUrl: string;
  accessToken: string | null;
  itemId: string;
  mediaSourceId: string;
  width: number;
  tileIndex: number;
}

const BASES = ["/api/jellyfin", "https://tentacle.example.org/api/jellyfin", "http://192.168.1.20:3001/api/jellyfin", ""];
// Des jetons de fantaisie, visiblement faux : le contrôle des secrets lit aussi les cas communs.
const TOKENS: Array<string | null> = [null, "", "jeton-de-test", "jeton avec espace", "a+b/c=d&e?f#g", "é😀~!*'()"];
const ITEMS = ["a1b2c3d4e5f60718293a4b5c6d7e8f90", "item avec espace", "série/1"];
const SOURCES = ["a1b2c3d4e5f60718293a4b5c6d7e8f90", "source & co", "été", ""];
const WIDTHS = [320, 160, 1920, 320.5, 0];
const TILES = [0, 1, 7, 123, 1e21, 2.5];

const INPUTS: Array<{ name: string; input: Input }> = [];
for (const baseUrl of BASES) {
  for (const accessToken of TOKENS) {
    const index = INPUTS.length;
    INPUTS.push({
      name: `base ${JSON.stringify(baseUrl)}, jeton ${JSON.stringify(accessToken)}`,
      input: {
        baseUrl,
        accessToken,
        itemId: ITEMS[index % ITEMS.length],
        mediaSourceId: SOURCES[index % SOURCES.length],
        width: WIDTHS[index % WIDTHS.length],
        tileIndex: TILES[index % TILES.length],
      },
    });
  }
}
// Chaque source, chaque largeur et chaque planche, avec et sans jeton.
for (const mediaSourceId of SOURCES) {
  for (const width of WIDTHS) {
    for (const tileIndex of TILES) {
      const index = INPUTS.length;
      INPUTS.push({
        name: `source ${JSON.stringify(mediaSourceId)}, largeur ${width}, planche ${tileIndex}`,
        input: {
          baseUrl: BASES[0],
          accessToken: TOKENS[index % TOKENS.length],
          itemId: ITEMS[index % ITEMS.length],
          mediaSourceId,
          width,
          tileIndex,
        },
      });
    }
  }
}

describe("URL d'une planche trickplay — parité", () => {
  parityCases("playback/trickplay.url.cases.json", INPUTS, (input) =>
    buildTrickplayTileUrl(input.baseUrl, input.accessToken, input.itemId, input.mediaSourceId, input.width, input.tileIndex));
});
