import { tvRating, tvRuntime, tvTags } from "@tentacle-tv/tv-core";
import type { MediaItem } from "@tentacle-tv/shared";
import type { TFunction } from "i18next";
import type { MetaItem } from "../../redesign/hero/MetaLine";
import type { WallTold } from "../../redesign/screens/library/wallTold";

/** Ce que l'on lit d'un titre visé, en plus de ce que sa liste portait déjà. */
export interface WallDetails {
  overview?: string;
  tags: string[];
}

export const detailsOf = (item: MediaItem, language: string): WallDetails => ({ overview: item.Overview?.replace(/\s+/g, " ").trim() || undefined, tags: tvTags(item, language) });

const GENRES_MAX = 3;

/** « 1958   2 h 08   Thriller, Romance   4K   VF · VOSTFR   ★ 8,2 » (artefact « Mue TV », `meta`). */
export function toldOf(item: MediaItem, details: WallDetails | undefined, t: TFunction, language: string): WallTold {
  const meta: MetaItem[] = [];
  if (item.ProductionYear) meta.push(String(item.ProductionYear));
  if (item.Type === "Series") {
    if (item.ChildCount) meta.push(t("common:seasonsCount", { count: item.ChildCount }));
  } else {
    const runtime = tvRuntime(item.RunTimeTicks);
    if (runtime) meta.push(runtime);
  }
  const genres = (item.Genres ?? []).slice(0, GENRES_MAX);
  if (genres.length > 0) meta.push(genres.join(", "));
  for (const badge of details?.tags ?? []) meta.push({ badge });
  if (item.CommunityRating) meta.push({ rating: tvRating(item.CommunityRating, language) });
  return { id: item.Id, title: item.Type === "Episode" ? item.SeriesName ?? item.Name : item.Name, meta, overview: details?.overview };
}
