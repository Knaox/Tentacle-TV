/**
 * Parité du LETTERBOX avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/preview/letterbox.rs`) — cas communs
 * `core/parity/discovery/previewLetterbox.cases.json`, rejoués au cœur par la porte
 * (`previewLetterbox`). Images synthétiques RÉDUITES (16 × 36 : les cas restent légers) :
 * bandes au pixel près, rognage borné au 2,4:1, et rien dans le doute.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { letterboxContentShare, letterboxCropScale, type CropGeometry } from "./previewLetterbox";

const W = 16;
const H = 36;
const WIDE: CropGeometry = { sourceAspect: 16 / 9, boxAspect: 16 / 9 };

interface PlainFrame {
  data: number[];
  width: number;
  height: number;
}

/** Une image dont `pixel(x, y)` donne la couleur (un gris, ou trois canaux). */
function frame(pixel: (x: number, y: number) => number | [number, number, number], width = W, height = H): PlainFrame {
  const data: number[] = [];
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const v = pixel(x, y);
      const [r, g, b] = typeof v === "number" ? [v, v, v] : v;
      data.push(r, g, b, 255);
    }
  }
  return { data, width, height };
}

const content = (x: number, y: number) => 70 + ((x * 7 + y * 3) % 120);
const letterbox = (bars: number, height = H) => frame((x, y) => {
  const fromEdge = Math.min(y, height - 1 - y);
  if (fromEdge < Math.floor(bars)) return 0;
  if (fromEdge === Math.floor(bars)) return Math.round(content(x, y) * (1 - (bars - Math.floor(bars))));
  return content(x, y);
}, W, height);
const barsFor = (aspect: number, height = H) => (height * (1 - (16 / 9) / aspect)) / 2;

const CASES: Array<{ frame: PlainFrame; geometry: CropGeometry }> = [
  { frame: frame(content), geometry: WIDE },
  { frame: letterbox(barsFor(2.39)), geometry: WIDE },
  { frame: letterbox(barsFor(2)), geometry: WIDE },
  { frame: letterbox(barsFor(2.76)), geometry: WIDE },
  { frame: letterbox((H * (1 - (4 / 3) / (16 / 9))) / 2), geometry: { sourceAspect: 4 / 3, boxAspect: 16 / 9 } },
  { frame: letterbox(barsFor(2.39, 72), 72), geometry: WIDE },
  // Dans le doute, rien.
  { frame: frame((x, y) => (x > 4 && x < 11 && y > 12 && y < 24 ? 200 : 0)), geometry: WIDE },
  { frame: frame((x, y) => (y < 8 ? 0 : content(x, y))), geometry: WIDE },
  { frame: frame(() => 0), geometry: WIDE },
  { frame: frame((x, y) => (y < 3 || y > H - 7 ? 0 : content(x, y))), geometry: WIDE },
  { frame: frame((x, y) => (y < 5 || y >= H - 5 ? 5 + ((x * 13 + y) % 20) : content(x, y))), geometry: WIDE },
  { frame: frame((x, y) => (x < 2 || x >= W - 2 ? 0 : content(x, y))), geometry: WIDE },
  { frame: frame(content, 6, 10), geometry: WIDE },
  { frame: { ...frame(content), data: frame(content).data.slice(0, 100) }, geometry: WIDE },
  // Le plus haut des trois canaux compte (une image colorée, un noir bleuté d'encodage).
  { frame: frame((x, y) => (Math.min(y, H - 1 - y) < 4 ? [0, 0, 12] : [content(x, y), 10, 30])), geometry: WIDE },
  { frame: letterbox(barsFor(2.39)), geometry: { sourceAspect: 0, boxAspect: 16 / 9 } },
  { frame: letterbox(barsFor(2.39)), geometry: { sourceAspect: 16 / 9, boxAspect: -1 } },
];

const named = <I>(inputs: I[]): ParityInput<I>[] => inputs.map((input, index) => ({ name: `cas ${index + 1}`, input }));

describe("letterbox — parité", () => {
  parityCases("discovery/previewLetterbox.cases.json", named(CASES), ({ frame: f, geometry }) => ({
    share: letterboxContentShare(f),
    scale: letterboxCropScale(f, geometry),
  }));
});
