import {
  externalCardActionEntries,
  i18n,
  resolveCardOverlay,
  resolveExternalCardOverlay,
  type CardOverlayVariant,
  type CardToggleStates,
  type MediaItem,
} from "@tentacle-tv/shared";
import type { SheetActionModel, SheetHeaderModel, SheetRatingModel } from "../../../src/redesign/screens/sheet/ActionSheetView";
import { sheetTitle } from "../../../src/redesignWiring/sheet/sheetHeader";
import { sheetRows, type SheetPlayTarget } from "../../../src/redesignWiring/sheet/sheetRows";
import type { BenchData } from "./benchData";
import { paletteOf, seriesOf } from "./models";

/**
 * Les grands panneaux du banc, résolus comme le câblage le fera : le modèle
 * partagé (`resolveCardOverlay` → `sheetRows` du branchement, ou sa version
 * hors bibliothèque) décide des gestes et de leur ordre, les libellés passent
 * par l'espace `cards`, ce que vise la lecture par `useCardSheetPlay`
 * (position d'une reprise, épisode d'une série).
 */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;

export interface SheetSceneModel {
  header: SheetHeaderModel;
  actions: SheetActionModel[];
  /** La note, quand le titre se note. */
  rating: SheetRatingModel | null;
}

/** Une note d'exemple (le compte de test n'en a posé aucune), et sa cible en résolution. */
export interface SheetRatingOptions {
  rating?: number | null;
  pending?: boolean;
}

/** L'état des bascules, lu comme `useCardToggles` (Ma liste = `Likes` hors série). */
export function statesOf(item: MediaItem, force?: Partial<CardToggleStates>): CardToggleStates {
  const ud = item.UserData;
  return {
    watchlist: ud?.Likes === true,
    favorite: ud?.IsFavorite === true,
    watched: ud?.Played === true,
    ...force,
  };
}

/** Ce que la lecture vise — `useCardSheetPlay`, sur l'instantané. */
export function playOf(data: BenchData, item: MediaItem): ({ resume: boolean } & SheetPlayTarget) | null {
  if (item.Type === "Series") {
    const next = data.list("nextUp").find((ep) => ep.SeriesId === item.Id) ?? data.list("resume").find((ep) => ep.SeriesId === item.Id);
    if (!next) return { resume: false };
    const started = (next.UserData?.PlaybackPositionTicks ?? 0) > 0;
    return { resume: started, episode: { season: next.ParentIndexNumber ?? null, number: next.IndexNumber ?? null } };
  }
  if (item.Type !== "Movie" && item.Type !== "Episode") return null;
  const ticks = item.UserData?.PlaybackPositionTicks ?? 0;
  const resume = ticks > 0 && item.UserData?.Played !== true;
  return { resume, positionTicks: resume ? ticks : null };
}

function headerOf(data: BenchData, item: MediaItem): SheetHeaderModel {
  const art = item.Type === "Episode" ? seriesOf(data, item) ?? item : item;
  return { ...sheetTitle(item, t), palette: paletteOf(data, art), imageUri: data.image(art.Id, "Primary") };
}

/** Le volet d'un titre de la bibliothèque. `dismissable` : un titre connu de TMDB, le cas courant. */
export function librarySheet(
  data: BenchData,
  item: MediaItem,
  variant: CardOverlayVariant,
  options: { force?: Partial<CardToggleStates>; providerFilter?: boolean; dismissable?: boolean } & SheetRatingOptions = {},
): SheetSceneModel {
  const play = playOf(data, item);
  const overlay = resolveCardOverlay({
    variant,
    inLibrary: true,
    playable: play !== null,
    resume: play?.resume,
    rateable: true,
    // Rien ne se garde hors ligne sur un téléviseur.
    offline: false,
  });
  const rating = overlay.rate ? { current: options.rating ?? null, pending: options.pending } : null;
  // Les lignes du branchement lui-même (`sheetRows`) : aucune copie au banc.
  const actions = sheetRows(
    { overlay, states: statesOf(item, options.force), play, inLibrary: true, dismissable: options.dismissable ?? true, providerFilterActive: options.providerFilter },
    t,
  );
  return { header: headerOf(data, item), actions, rating };
}

/** Le panneau d'un titre ABSENT de la bibliothèque (Vigie) : « Demander » en tête. */
export function externalSheet(data: BenchData, item: MediaItem, requestLabel: string): SheetSceneModel {
  const overlay = resolveExternalCardOverlay({
    variant: "reco",
    request: { mode: "direct", label: requestLabel, href: null },
    identified: true,
  });
  const actions: SheetActionModel[] = externalCardActionEntries(overlay, { watchlist: false, favorite: false }).map((entry) => {
    const label = entry.label ?? t(`cards:${entry.labelKey}`);
    return { kind: entry.kind, name: label, label, active: entry.active };
  });
  return { header: headerOf(data, item), actions, rating: overlay.rate ? { current: null } : null };
}
