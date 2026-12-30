import { useRef } from "react";
import { useMediaItem } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { heroArtWindow, HERO_MAX_ITEMS } from "@tentacle-tv/tv-core";

/**
 * L'art des titres du héros, chargé d'avance : la fiche de chacun (la série
 * pour un épisode), par `useMediaItem` — le cache même de la page de détail,
 * que les gestes de Ma liste patchent. La scène trouve ainsi le fond et les
 * genres de chaque titre prêts quand le focus y arrive.
 *
 * Cinq à la fois, ceux autour de la vignette visée (tv-core `heroArtWindow`) : la
 * bande peut en avoir douze. Cinq appels fixes, un par place ; un titre garde la
 * sienne quand la fenêtre glisse, et ce qui a été lu reste lu.
 */

export const artIdOf = (item: MediaItem | null | undefined): string | undefined =>
  item?.Type === "Episode" && item.SeriesId ? item.SeriesId : item?.Id;

export interface HeroArts {
  /** L'art chargé du titre, ou rien. */
  artOf: (item: MediaItem) => MediaItem | undefined;
  /** Son chargement est fini — réussi ou non. */
  settled: (item: MediaItem) => boolean;
}

export function useHeroArts(items: readonly MediaItem[], index: number): HeroArts {
  const { start, end } = heroArtWindow(index, items.length);
  const ids = Array.from({ length: HERO_MAX_ITEMS }, (): string | undefined => undefined);
  for (let i = start; i < end; i++) ids[i % HERO_MAX_ITEMS] = artIdOf(items[i]);
  const q0 = useMediaItem(ids[0]);
  const q1 = useMediaItem(ids[1]);
  const q2 = useMediaItem(ids[2]);
  const q3 = useMediaItem(ids[3]);
  const q4 = useMediaItem(ids[4]);
  const queries = [q0, q1, q2, q3, q4];

  // Les requêtes rendent un objet neuf à chaque rendu : l'index ne se refait
  // que quand une place change d'identifiant, de données ou d'échec.
  const signature = ids
    .map((id, i) => `${id ?? ""}:${queries[i].dataUpdatedAt}:${queries[i].isError ? 1 : 0}`)
    .join("|");
  const cache = useRef<{ signature: string; arts: HeroArts; byId: Map<string, MediaItem> } | null>(null);
  if (cache.current?.signature !== signature) {
    // Un titre sorti de la fenêtre garde l'art déjà lu, tant qu'il est dans la bande.
    const strip = new Set(items.map(artIdOf));
    const byId = new Map([...(cache.current?.byId ?? [])].filter(([id]) => strip.has(id)));
    const failed = new Set<string>();
    ids.forEach((id, i) => {
      if (!id) return;
      const data = queries[i].data;
      if (data && data.Id === id) byId.set(id, data);
      else if (queries[i].isError) failed.add(id);
    });
    cache.current = {
      signature,
      byId,
      arts: {
        artOf: (item) => {
          const id = artIdOf(item);
          return id ? byId.get(id) : undefined;
        },
        settled: (item) => {
          const id = artIdOf(item);
          return !id || byId.has(id) || failed.has(id);
        },
      },
    };
  }
  return cache.current.arts;
}
