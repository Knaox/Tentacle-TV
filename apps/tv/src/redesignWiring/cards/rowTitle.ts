import type { MediaItem } from "@tentacle-tv/shared";
import type { RowTitle } from "@tentacle-tv/tv-core";

/** Le titre d'une carte, pour le focus qui le suit : l'item, et la série dont l'épisode suivant prendra la place. */
export function rowTitleOf(item: MediaItem): RowTitle {
  return { id: item.Id, group: item.Type === "Episode" ? item.SeriesId : undefined };
}
