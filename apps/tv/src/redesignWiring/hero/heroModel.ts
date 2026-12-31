import type { TFunction } from "i18next";
import type { useJellyfinClient } from "@tentacle-tv/api-client";
import { extractMediaQuality, type MediaItem } from "@tentacle-tv/shared";
import { tvEpisodeCode, tvRating, tvRuntime, tvTimeLeft } from "@tentacle-tv/tv-core";
import { isLogoLegibleOnDark } from "../../redesign/color/artworkPalette";
import type { HeroModel, HeroPress, HeroStripItem } from "../../redesign/hero/heroTypes";
import type { MetaItem } from "../../redesign/hero/MetaLine";
import { stripTileOf, useStripTile } from "../../redesign/hero/sceneLayout";
import { backdropUriOf, blurHashOf, landscapeOf, logoUriOf, paletteOfItem, progressOf, SCENE_BACKDROP_WIDTH } from "../cards/cardArtwork";
import { timeLeftOf } from "../cards/cardFacts";
import { imagePixels } from "../cards/imagePixels";

/**
 * Le titre d'une scène (`HeroScene`) et sa bande, d'après l'artefact « Mue TV »
 * (`told`, `scene`) : l'art d'un épisode est celui de sa SÉRIE (fond, genres,
 * couleur) ; sa vignette, son image à lui.
 */
type ImageClient = ReturnType<typeof useJellyfinClient>;

/** « S1 · É2 · Nom » — le repère d'un épisode. */
export function episodeLabel(item: MediaItem, withName = true, language = "fr"): string {
  const code = tvEpisodeCode(item.ParentIndexNumber, item.IndexNumber, language);
  return withName && item.Name ? `${code} · ${item.Name}` : code;
}

/** Au plus tant d'étiquettes de qualité dans une ligne d'infos (`meta`, `js/kit.js`). */
const TAGS = 3;

/** « 4K », « HDR », « Atmos », « VF · VO » : ce que le fichier a, le plus parlant d'abord. */
export function qualityTagsOf(item: MediaItem): string[] {
  const quality = extractMediaQuality(item);
  const tags = [
    quality.resolution === "4K" ? "4K" : quality.resolution ? "HD" : null,
    quality.isDolbyVision ? "Dolby Vision" : quality.isHDR ? "HDR" : null,
    quality.isDolbyAtmos ? "Atmos" : null,
    quality.audioLabels.slice(0, 2).map((label) => label.token).join(" · ") || null,
  ];
  return tags.filter((tag): tag is string => tag !== null);
}

/** La ligne d'infos d'un titre (`meta`, `js/kit.js`) : « 2012   2 h 12   Thriller, Drame   4K   HDR   ★ 7,4 ». */
export function metaOf(item: MediaItem, t: TFunction, options: { genres?: number; quality?: boolean; language?: string } = {}): MetaItem[] {
  const meta: MetaItem[] = [];
  if (item.ProductionYear) meta.push(String(item.ProductionYear));
  if (item.Type === "Series") {
    if (item.ChildCount) meta.push(t("common:seasonsCount", { count: item.ChildCount }));
  } else {
    const runtime = tvRuntime(item.RunTimeTicks);
    if (runtime) meta.push(runtime);
  }
  const genres = (item.Genres ?? []).slice(0, options.genres ?? 3);
  if (genres.length) meta.push(genres.join(", "));
  if (options.quality !== false) for (const badge of qualityTagsOf(item).slice(0, TAGS)) meta.push({ badge });
  if (item.CommunityRating) meta.push({ rating: tvRating(item.CommunityRating, options.language ?? "fr") });
  return meta;
}

/** Le logo, seulement s'il se lit sur la scène sombre — sinon le titre s'écrit. */
export function legibleLogoOf(client: ImageClient, item: MediaItem, width?: number): string | undefined {
  const uri = logoUriOf(client, item, width);
  return uri && isLogoLegibleOnDark(blurHashOf(item, "Logo")) ? uri : undefined;
}

/** Les genres dits dans la scène, au plus. */
const SCENE_GENRES = 3;

/** Les pixels d'une vignette à la taille réglée ; une petite garde l'image de la normale, déjà en cache. */
export function useStripPixels(): number {
  return imagePixels(Math.max(useStripTile().width, stripTileOf("normal").width));
}

/** Une vignette de la bande ; `started` : la bande des reprises, avec la barre et ce qu'il reste. */
export function stripItemOf(client: ImageClient, item: MediaItem, started: boolean, pixels: number): HeroStripItem {
  // Un film : son fond, sans titre incrusté — le nom est écrit dessous ; un épisode : son image.
  const wide = item.Type === "Episode" ? undefined : backdropUriOf(client, item, pixels);
  return {
    id: item.Id,
    title: (item.Type === "Episode" ? item.SeriesName : null) ?? item.Name ?? "",
    imageUri: wide ?? landscapeOf(client, item, pixels).uri,
    progress: started ? progressOf(item) : undefined,
    palette: started ? undefined : paletteOfItem(item),
    note: started ? tvTimeLeft(item.RunTimeTicks, item.UserData?.PlayedPercentage) ?? undefined : undefined,
  };
}

export interface SceneInput {
  /** Ce que OK lance : le film, la série, ou l'épisode à reprendre. */
  item: MediaItem;
  /** Son art : la série d'un épisode quand elle est chargée, sinon l'item. */
  art: MediaItem;
  /** « 94 % pour vous, … » : une suggestion. */
  reason?: string;
  press: HeroPress;
  strip: readonly HeroStripItem[];
  index: number;
  language: string;
}

/**
 * Ce que la scène dit d'un titre. Une reprise : l'année (ou l'épisode), les
 * genres, la définition, « Encore 5 min » dans la couleur vive. Une suggestion :
 * la même ligne, la note à la fin.
 */
export function sceneModelOf(client: ImageClient, t: TFunction, { item, art, reason, press, strip, index, language }: SceneInput): HeroModel {
  const episode = item.Type === "Episode";
  const genres = (art.Genres ?? []).slice(0, SCENE_GENRES).join(", ");
  const definition = qualityTagsOf(item).find((tag) => tag === "4K" || tag === "HD");
  const left = press === "play" ? timeLeftOf(item, t) : undefined;
  const rating = art.CommunityRating ? { rating: tvRating(art.CommunityRating, language) } : null;
  const place = episode
    ? [t("cards:episodePlace", { season: item.ParentIndexNumber ?? "?", episode: item.IndexNumber ?? "?" }), item.Name].filter(Boolean).join(" · ")
    : art.ProductionYear ? String(art.ProductionYear) : null;
  const meta: (MetaItem | null)[] = [place, genres || null, definition ? { badge: definition } : null, left ? { accent: left } : rating];
  return {
    id: item.Id,
    reason,
    title: (episode ? item.SeriesName : null) ?? art.Name ?? item.Name ?? "",
    backdropUri: backdropUriOf(client, art, SCENE_BACKDROP_WIDTH) ?? backdropUriOf(client, item, SCENE_BACKDROP_WIDTH),
    meta: meta.filter((entry): entry is MetaItem => entry !== null),
    synopsis: (episode ? item.Overview ?? art.Overview : art.Overview ?? item.Overview) ?? undefined,
    palette: paletteOfItem(art, episode ? null : item),
    press,
    strip,
    index,
  };
}
