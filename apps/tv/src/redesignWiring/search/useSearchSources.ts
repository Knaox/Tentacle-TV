import { useMemo } from "react";
import type { TFunction } from "i18next";
import { useJellyfinClient } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { blurHashOf, posterUriOf } from "../cards/cardArtwork";
import { FOCUS_ZOOM, imagePixels } from "../cards/imagePixels";
import { useCardModelFactory } from "../cards/cardModels";
import { TILE, TOP_POSTER } from "../../redesign/screens/search/searchViewModel";
import { skinOfArtwork } from "../../redesign/skin/artworkSkin";
import type { SearchModelSources } from "./searchModels";

/** Chaque image à la taille où elle s'affiche (`imagePixels` : le double sur une Apple TV 4K). */
const POSTER_HEIGHT = { tile: imagePixels(TILE.height, FOCUS_ZOOM), top: imagePixels(TOP_POSTER.height) } as const;
const PORTRAIT_WIDTH = imagePixels(TILE.width, FOCUS_ZOOM);

/**
 * Ce que le modèle de la recherche tire de l'app : les adresses d'images du
 * client Jellyfin, la vignette d'un épisode, la couleur d'un titre. Un résultat
 * du moteur est un sous-ensemble de `MediaItem` : il se lit tel quel.
 */
export function useSearchSources(t: TFunction): SearchModelSources {
  const client = useJellyfinClient();
  const factory = useCardModelFactory();
  return useMemo<SearchModelSources>(
    () => ({
      t,
      full: (item) => item as unknown as MediaItem,
      episode: (item, subtitle) => factory(item, { variant: "landscape", subtitle: () => subtitle }),
      poster: (item, place) => posterUriOf(client, item, POSTER_HEIGHT[place]),
      skin: (item) => {
        const hash = blurHashOf(item, "Backdrop") ?? blurHashOf(item, "Primary");
        return hash ? skinOfArtwork(hash) : undefined;
      },
      portrait: (person) =>
        person.imageTag ? client.getImageUrl(person.id, "Primary", { width: PORTRAIT_WIDTH, tag: person.imageTag, quality: 85 }) : undefined,
    }),
    [t, client, factory],
  );
}
