import type { JellyfinClient } from "@tentacle-tv/api-client";
import { resolvePosterImage, type MediaItem } from "@tentacle-tv/shared";
import { tvRuntime } from "@tentacle-tv/tv-core";
import type { SheetHeaderModel } from "../../redesign/screens/sheet/ActionSheetView";
import { SHEET_POSTER } from "../../redesign/screens/sheet/SheetHeader";
import { NEUTRAL_PALETTE } from "../../redesign/color/artworkPalette";
import { paletteOfItem } from "../cards/cardArtwork";
import { imagePixels } from "../cards/imagePixels";

/**
 * L'en-tête du volet : l'affiche, le titre, et une ligne (artefact « Mue TV »).
 * Un film dit son année et sa durée, une série son année et « Série ». Un
 * épisode ou une saison ont le visage de leur SÉRIE, et la ligne dit lesquels :
 * la note et « Vu » s'appliquent à eux.
 */

type Translate = (key: string, options?: Record<string, unknown>) => string;

const POSTER_HEIGHT = imagePixels(SHEET_POSTER.height);

const line = (parts: ReadonlyArray<string | null | undefined>) => parts.filter(Boolean).join(" · ") || null;

/** « S1 · É3 ». */
export function episodeMark(t: Translate, season: number | null | undefined, number: number | null | undefined): string | null {
  return season != null && number != null ? t("cards:sheet.episode", { season, episode: number }) : null;
}

/** Le titre et sa ligne : les mots seuls, les mêmes au banc. */
export function sheetTitle(item: MediaItem, t: Translate): Pick<SheetHeaderModel, "title" | "subtitle"> {
  const year = item.ProductionYear ? String(item.ProductionYear) : null;
  switch (item.Type) {
    case "Episode":
      return { title: item.SeriesName ?? item.Name, subtitle: line([episodeMark(t, item.ParentIndexNumber, item.IndexNumber), item.Name]) };
    case "Season":
      return { title: item.SeriesName ?? item.Name, subtitle: item.SeriesName ? item.Name : year };
    case "Series":
      return { title: item.Name, subtitle: line([year, t("cards:sheet.series")]) };
    case "BoxSet":
      return { title: item.Name, subtitle: item.ChildCount ? t("search:titles", { count: item.ChildCount }) : year };
    default:
      return { title: item.Name, subtitle: line([year, tvRuntime(item.RunTimeTicks)]) };
  }
}

/** `year` : ce que la carte sait d'une recommandation avant que sa fiche ne soit là. */
export function sheetHeader(client: JellyfinClient, item: MediaItem, t: Translate, year?: number | null): SheetHeaderModel {
  const image = item.Id.startsWith("reco:") ? null : resolvePosterImage(item, "series");
  const palette = paletteOfItem(item);
  return {
    ...sheetTitle(year != null && item.ProductionYear == null ? { ...item, ProductionYear: year } : item, t),
    palette: palette === NEUTRAL_PALETTE ? undefined : palette,
    imageUri: image
      ? client.getImageUrl(image.id, image.type, { height: POSTER_HEIGHT, quality: 85, ...(image.tag ? { tag: image.tag } : {}) })
      : undefined,
  };
}
