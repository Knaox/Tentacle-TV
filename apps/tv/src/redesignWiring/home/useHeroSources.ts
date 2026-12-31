import { useMemo, useRef } from "react";
import { useFeaturedItems, useHomeLayout, useMediaItem, useResumeItems, type RecoRowItem } from "@tentacle-tv/api-client";
import { hasHeroImage, recoHeroKindOf, type MediaItem } from "@tentacle-tv/shared";
import {
  heroChoiceOf,
  heroItemsFrom,
  heroModeOf,
  heroOwnSource,
  heroResumesFrom,
  heroStep,
  type HeroInputs,
  type HeroSource,
  type HeroStand,
} from "@tentacle-tv/tv-core";
import { useHeroEyes, useHeroWait } from "./heroPatience";
import { useHomeRecoHero } from "./useHomeRecoHero";
import { useKeepHero, useKeptHero } from "./useKeptHero";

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
  const featuredQuery = useFeaturedItems();
  const featuredList = settledList(featuredQuery);
  const resume = useMemo(() => heroResumesFrom(resumeList, hasHeroImage), [resumeList]);
  const featured = useMemo(() => withImage(featuredList), [featuredList]);

  const fixedId = mode === "fixed" ? (layoutQuery.data?.heroFixedItemId ?? undefined) : undefined;
  const fixedQuery = useMediaItem(fixedId);
  // Le titre fixe effacé (404) ou sans aucune image : « aucun », le repli.
  const fixedData = fixedQuery.data?.Id === fixedId ? fixedQuery.data : undefined;
  const fixed = !fixedId ? null : fixedData ? (hasHeroImage(fixedData) ? fixedData : null) : fixedQuery.isError ? null : undefined;

  const reco = useHomeRecoHero(recoHeroKindOf(mode));

  const choice = heroChoiceOf(mode, fixedId);
  const kept = useKeptHero(choice);
  // Un serveur en panne n'est pas « rien à montrer » : les titres gardés valent mieux que les reprises.
  const holds = kept !== null;
  const featuredIn = holds && featuredQuery.isError && !featuredQuery.data ? undefined : featured;
  const fixedIn = holds && fixedQuery.isError && !fixedData ? undefined : fixed;
  const recoIn = holds && reco.failed ? undefined : reco.items;
  const inputs = useMemo<HeroInputs<MediaItem>>(
    () => ({ resume, featured: featuredIn, fixed: fixedIn, reco: withImage(recoIn) }),
    [resume, featuredIn, fixedIn, recoIn],
  );
  useKeepHero(choice, useMemo(() => (mode ? heroItemsFrom(heroOwnSource(mode), inputs) : NONE), [mode, inputs]), reco.recoOf);
  // Un repli n'est que provisoire, et rien ne saute sous les yeux : `heroStep` part de ce que la scène montre.
  const waitedOut = useHeroWait(choice);
  const { watched, touched } = useHeroEyes();
  const shown = useRef<HeroStand<MediaItem> | null>(null);
  const stand = useMemo(
    () => (shown.current = heroStep(shown.current, { mode, choice, inputs, remembered: kept?.items, waitedOut, watched, touched })),
    [mode, choice, inputs, kept, waitedOut, watched, touched],
  );

  // La raison d'un titre gardé est gardée avec lui.
  const keptRecos = useMemo(() => new Map(kept?.recos.flatMap((one) => (one.jellyfinItemId ? [[one.jellyfinItemId, one] as const] : []))), [kept]);
  return { items: stand?.items ?? NONE, source: stand?.source ?? null, recoOf: stand?.kept ? keptRecos : reco.recoOf };
}
