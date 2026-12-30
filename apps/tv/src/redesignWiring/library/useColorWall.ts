import { useMemo } from "react";
import { useJellyfinClient, useWholeLibrary } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { spectrumBars, spectrumTitleOf } from "@tentacle-tv/tv-core";
import { catalogParams, type LibraryFilterState } from "../../hooks/libraryCatalogParams";
import { usePlatformFilter } from "../../hooks/usePlatformFilter";
import { skinOfArtwork } from "../../redesign/skin/artworkSkin";
import { skinColors } from "../../redesign/skin/skin";
import { lineHeight, posterWidth } from "../../redesign/screens/library/gridGeometry";
import { useGridColumns } from "../../redesign/screens/library/PosterGrid";
import type { PosterWallProps } from "../../redesign/screens/library/PosterWall";
import type { WallCard } from "../../redesign/screens/library/WallLine";
import { posterUriOf } from "../cards/cardArtwork";
import { imagePixels } from "../cards/imagePixels";
import { posterHashOf, useColorOrder } from "./useColorOrder";
import { useWallTold } from "./useWallTold";

const NO_ITEMS: MediaItem[] = [];

export interface ColorWall {
  /** Les titres du mur, dans l'ordre de l'écran. */
  items: readonly MediaItem[];
  loading: boolean;
  failed: boolean;
  retry: () => void;
  view: Omit<PosterWallProps, "tools" | "loading" | "empty" | "onPressCard" | "onLongPressCard">;
}

/** Les affiches d'un mur : une adresse par titre, rien de plus. */
export function useWallCards(items: readonly MediaItem[]): WallCard[] {
  const client = useJellyfinClient();
  // À la taille où elle s'affiche, ni plus : le mur en montre vingt-quatre à la fois.
  const pixels = imagePixels(lineHeight(posterWidth(useGridColumns())));
  return useMemo(
    () => items.map((item) => ({ id: item.Id, title: item.SeriesName ?? item.Name, posterUri: posterUriOf(client, item, pixels), opensWall: item.Type === "BoxSet" ? true : undefined })),
    [client, items, pixels],
  );
}

/**
 * Une bibliothèque RANGÉE PAR COULEUR (artefact « Mue TV », `films-couleur`) :
 * lue en entier avec les filtres posés, rangée en arc-en-ciel, son spectre et ce
 * que l'on vise. Éteint (`on` faux), rien n'est demandé.
 */
export function useColorWall(libraryId: string, filters: LibraryFilterState, on: boolean): ColorWall {
  const params = useMemo(() => catalogParams(filters), [filters]);
  const { data, isError, refetch } = useWholeLibrary(libraryId, params, on);
  const { filteredItems } = usePlatformFilter(on ? data ?? NO_ITEMS : NO_ITEMS, filters.platformIds);
  const kept = filters.platformIds.length > 0 ? filteredItems : data;
  const ordered = useColorOrder(on && data ? kept : undefined);
  const items = ordered ?? NO_ITEMS;
  const cards = useWallCards(items);
  const { source, onFocusCard, onSettled } = useWallTold(items);
  // La couleur du FILM, quel que soit le thème choisi : c’est elle qui range le mur.
  const spectrum = useMemo(() => {
    const bars = spectrumBars(items.length);
    return bars === 0 ? null : Array.from({ length: bars }, (_, bar) => skinColors(skinOfArtwork(posterHashOf(items[spectrumTitleOf(bar, items.length, bars)]))).key);
  }, [items]);
  const view = useMemo(() => ({ told: source, cards, spectrum, onFocusCard, onSettled }), [source, cards, spectrum, onFocusCard, onSettled]);
  return { items, loading: on && !ordered && !isError, failed: on && isError && !data, retry: refetch, view };
}
