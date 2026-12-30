import type { MediaItem } from "@tentacle-tv/shared";
import { spectrumBars, spectrumTitleOf } from "@tentacle-tv/tv-core";
import type { TFunction } from "i18next";
import { skinOfArtwork } from "../../../src/redesign/skin/artworkSkin";
import { skinColors } from "../../../src/redesign/skin/skin";
import type { PosterWallProps } from "../../../src/redesign/screens/library/PosterWall";
import { createWallTold } from "../../../src/redesign/screens/library/wallTold";
import { detailsOf, toldOf } from "../../../src/redesignWiring/library/wallDetails";
import { posterHashOf } from "../../../src/redesignWiring/library/useColorOrder";
import type { BenchData } from "./benchData";

/**
 * Un MUR au banc, comme l'app le monte (`useColorWall`, `useWallTold`), sans
 * serveur : les titres dans l'ordre donné, leur affiche, ce que la tête dit de
 * celui que l'on vise, et le spectre.
 */
export function wallOf(data: BenchData, t: TFunction, items: readonly MediaItem[], options: { spectrum: boolean; image?: (item: MediaItem) => string | undefined }): Omit<PosterWallProps, "tools"> {
  const told = createWallTold();
  const tell = (index: number) => {
    const item = items[index];
    told.set(item ? toldOf(item, detailsOf(item, "fr"), t, "fr") : null, index);
  };
  tell(0);
  const bars = options.spectrum ? spectrumBars(items.length) : 0;
  return {
    told,
    cards: items.map((item) => ({ id: item.Id, title: item.Name, posterUri: options.image ? options.image(item) : data.image(item.Id, "Primary") })),
    spectrum: bars === 0 ? null : Array.from({ length: bars }, (_, bar) => skinColors(skinOfArtwork(posterHashOf(items[spectrumTitleOf(bar, items.length, bars)]))).key),
    onFocusCard: (_card, index) => tell(index),
    onLongPressCard: () => undefined,
  };
}
