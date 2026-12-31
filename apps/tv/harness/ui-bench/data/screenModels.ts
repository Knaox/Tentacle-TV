import { i18n, type MediaItem } from "@tentacle-tv/shared";
import type { HeroModel, HeroPress } from "../../../src/redesign/hero/heroTypes";
import type { MetaItem } from "../../../src/redesign/hero/MetaLine";
import type { NavRailProps } from "../../../src/redesign/nav/NavRail";
import { metaOf as wiredMetaOf, sceneModelOf, stripItemOf } from "../../../src/redesignWiring/hero/heroModel";
import type { BenchData } from "./benchData";
import { benchNav } from "./navModels";

/** Une vignette de la bande : l'image de l'instantané est la même à toutes les tailles. */
const BENCH_TILE_PIXELS = 624;

/**
 * Les props communes à plusieurs écrans : la navigation (les vraies
 * bibliothèques du compte), la ligne de métadonnées d'une œuvre, un héros.
 */

export function navOf(data: BenchData, activeKey: string, expanded = false): NavRailProps {
  return benchNav(data, activeKey, { expanded });
}

/** La ligne d'infos d'une œuvre, celle de l'app. */
export function metaOf(item: MediaItem, options: { genres?: number; quality?: boolean } = {}): MetaItem[] {
  return wiredMetaOf(item, i18n.t, { ...options, language: i18n.language });
}

/** L'art d'un titre vient de l'instantané : le vrai câblage (`heroModel.ts`) s'en sert comme d'un serveur. */
export const imagesOf = (data: BenchData) => ({ getImageUrl: (id: string, type: string) => data.image(id, type as never) }) as never;

export interface HeroOptions {
  /** Les titres de la bande ; sans : celui-ci seul. */
  items?: readonly MediaItem[];
  /** Une suggestion : sa raison, et OK ouvre la fiche. Sans : une reprise, OK la lit. */
  reason?: string;
  press?: HeroPress;
}

/** La scène d'une œuvre, construite par le câblage de l'app. */
export function heroOf(data: BenchData, item: MediaItem, { items = [item], reason, press = reason ? "detail" : "play" }: HeroOptions = {}): HeroModel {
  const client = imagesOf(data);
  const art = (item.SeriesId ? data.item(item.SeriesId) : undefined) ?? item;
  return sceneModelOf(client, i18n.t, {
    item,
    art,
    reason,
    press,
    strip: items.map((title) => stripItemOf(client, title, press === "play", BENCH_TILE_PIXELS)),
    index: Math.max(0, items.findIndex((title) => title.Id === item.Id)),
    language: i18n.language,
  });
}
