import { useMemo, useRef } from "react";
import { useFeaturedItems, useHomeLayout, useMediaItem, useResumeItems, type RecoRowItem } from "@tentacle-tv/api-client";
import { hasHeroImage, recoHeroKindOf, type MediaItem } from "@tentacle-tv/shared";
import {
  heroChoiceOf,
  heroModeOf,
  heroResumesFrom,
  heroStep,
  type HeroInputs,
  type HeroSource,
  type HeroStand,
} from "@tentacle-tv/tv-core";
import { useHeroWait, useHeroWatched } from "./heroPatience";
import { useHomeRecoHero } from "./useHomeRecoHero";

export interface HeroSources {
  items: readonly MediaItem[];
  /** D'où viennent les titres ; `null` : pas encore connu — l'accueil attend. */
  source: HeroSource | null;
  /** La recommandation d'un titre tiré de « Pour vous » (sa raison). */
  recoOf: ReadonlyMap<string, RecoRowItem>;
}

const NONE: MediaItem[] = [];

/** Une source en échec ne s'attend plus : elle vaut « rien » (une identité stable : le héros ne se refait pas). */
function settledList(query: { data?: MediaItem[]; isError: boolean }): MediaItem[] | undefined {
  return query.data ?? (query.isError ? NONE : undefined);
}

/**
 * Les seuls titres qui ANNONCENT une image (shared `hasHeroImage`, la règle du
 * web et du mobile) : Jellyfin 10.11 ignore `HasBackdrop` dans la sélection
 * (mesuré), et un titre sans image laissait un héros sans décor. Une source
 * qui n'en garde aucun cède la place au repli de tv-core. Les reprises, elles,
 * restent toutes (`heroResumesFrom`).
 */
function withImage(list: readonly MediaItem[] | undefined): MediaItem[] | undefined {
  if (!list) return undefined;
  return list.every(hasHeroImage) ? (list as MediaItem[]) : list.filter(hasHeroImage);
}

/**
 * Les titres du héros selon le mode que le compte a choisi — gardé par le
 * SERVEUR (`useHomeLayout`, la mise en page de l'accueil, persistée : connue
 * dès le démarrage à froid), le même que le web, le bureau et le mobile. Les
 * règles sont celles de tv-core (`hero/heroSource.ts`) : ici, seulement les
 * lectures.
 */
export function useHeroSources(): HeroSources {
  const layoutQuery = useHomeLayout();
  // Sans serveur Tentacle, la mise en page ne se demande pas (`useHomeLayout`) : la reprise, jamais une attente sans fin.
  const mode = heroModeOf(layoutQuery.data, layoutQuery.isError || layoutQuery.fetchStatus === "idle");
  const resumeList = settledList(useResumeItems());
  const featuredList = settledList(useFeaturedItems());
  const resume = useMemo(() => heroResumesFrom(resumeList, hasHeroImage), [resumeList]);
  const featured = useMemo(() => withImage(featuredList), [featuredList]);

  const fixedId = mode === "fixed" ? (layoutQuery.data?.heroFixedItemId ?? undefined) : undefined;
  const fixedQuery = useMediaItem(fixedId);
  // Le titre fixe effacé (404) ou sans aucune image : « aucun », le repli.
  const fixedData = fixedQuery.data?.Id === fixedId ? fixedQuery.data : undefined;
  const fixed = !fixedId ? null : fixedData ? (hasHeroImage(fixedData) ? fixedData : null) : fixedQuery.isError ? null : undefined;

  const reco = useHomeRecoHero(recoHeroKindOf(mode));

  const inputs = useMemo<HeroInputs<MediaItem>>(
    () => ({ resume, featured, fixed, reco: withImage(reco.items) }),
    [resume, featured, fixed, reco.items],
  );
  // Un repli n'est que provisoire, et rien ne saute sous les yeux : `heroStep` part de ce que la scène montre.
  const choice = heroChoiceOf(mode, fixedId);
  const waitedOut = useHeroWait(choice);
  const watched = useHeroWatched();
  const shown = useRef<HeroStand<MediaItem> | null>(null);
  const stand = useMemo(
    () => (shown.current = heroStep(shown.current, { mode, choice, inputs, waitedOut, watched })),
    [mode, choice, inputs, waitedOut, watched],
  );

  return { items: stand?.items ?? NONE, source: stand?.source ?? null, recoOf: reco.recoOf };
}
