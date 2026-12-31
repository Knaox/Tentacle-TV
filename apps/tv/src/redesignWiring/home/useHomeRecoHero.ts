import { useMemo, useRef } from "react";
import { useRecoPageVisit, useRecoSettings, selectHeroSlides, type RecoRowItem } from "@tentacle-tv/api-client";
import { topRecoHeroItems, type MediaItem, type RecoHeroKind } from "@tentacle-tv/shared";
import { heroRecoPicks } from "@tentacle-tv/tv-core";
import { useItemsByIdsState } from "../items/useItemsByIds";

const EMPTY: number[] = [];

export interface HomeRecoHero {
  /** Les titres tirés, résolus en items Jellyfin ; `undefined` tant qu'ils ne le sont pas. */
  items: MediaItem[] | undefined;
  /** La recommandation de chaque titre tiré (sa raison). */
  recoOf: ReadonlyMap<string, RecoRowItem>;
  /** La page n'a pas pu se lire : ce n'est pas « rien à recommander ». */
  failed: boolean;
}

/**
 * Le héros en mode `reco` : un tirage de la rangée « Pour vous » de LA page
 * du filtre du compte — la même requête que les rangées reco de l'accueil et
 * que « Pour vous » (aucune lecture en plus), le même tirage que le web et le
 * mobile (`selectHeroSlides`, une graine par montage). « Pour vous — Films /
 * Séries » (`kind`) ne tire rien : les mieux recommandés du genre, dans
 * l'ordre servi (shared `topRecoHeroItems`). Le téléviseur ne prend que des
 * titres EN bibliothèque : rien à demander à trois mètres. « Pour vous » n'en a
 * aucun : « Dans votre bibliothèque » prend sa place (tv-core `heroRecoPicks`).
 */
const inLibrary = (item: RecoRowItem): boolean => item.jellyfinItemId !== null;

export function useHomeRecoHero(kind: RecoHeroKind | null): HomeRecoHero {
  const enabled = kind !== null;
  const settings = useRecoSettings();
  // Le filtre du compte d'abord (cf. `useHomeRecoSource`) : la page non filtrée ne part jamais avant.
  const settingsReady = settings.isSuccess || settings.isError;
  const page = useRecoPageVisit(settings.data?.providerFilter ?? EMPTY, { enabled: enabled && settingsReady });
  const seed = useRef(Math.random());
  const drawn = useMemo(() => {
    return heroRecoPicks(page.data?.rows, (rows) => {
      if (kind === "movie" || kind === "tv") return topRecoHeroItems(rows, kind, { accept: inLibrary });
      const forYou = rows.find((row) => row.key === "forYou")?.items ?? [];
      return selectHeroSlides(forYou.filter(inLibrary), seed.current);
    });
  }, [page.data, kind]);
  const ids = useMemo(() => drawn.map((reco) => reco.jellyfinItemId as string), [drawn]);
  const { items, settled } = useItemsByIdsState(ids);

  return useMemo(() => {
    const recoOf = new Map(drawn.map((reco) => [reco.jellyfinItemId as string, reco]));
    const failed = enabled && page.isError && !page.data;
    if (!enabled) return { items: undefined, recoOf, failed };
    if (failed) return { items: [], recoOf, failed };
    if (!page.data || !settled) return { items: undefined, recoOf, failed };
    return { items: ids.flatMap((id) => items.get(id) ?? []), recoOf, failed };
  }, [enabled, page.isError, page.data, settled, drawn, ids, items]);
}
