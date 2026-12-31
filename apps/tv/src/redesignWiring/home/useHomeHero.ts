import { useCallback, useEffect, useMemo, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useJellyfinClient } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { cardPressOf, heroArtWindow, heroShown, holdPanelOf, type RowTitle, type TitleFollow } from "@tentacle-tv/tv-core";
import type { HeroModel } from "../../redesign/hero/heroTypes";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { backdropUriOf, SCENE_BACKDROP_WIDTH } from "../cards/cardArtwork";
import { sceneModelOf, stripItemOf, useStripPixels } from "../hero/heroModel";
import { rowTitleOf } from "../cards/rowTitle";
import { useStripIndex } from "../hero/useStripIndex";
import { recoLeadOf } from "../reco/recoLead";
import { prefetchImage, useHeroImageReady } from "./heroImageReady";
import { useHeroArts } from "./useHeroArts";
import { useHeroSources } from "./useHeroSources";

/**
 * La scène de l'accueil : les reprises, cinq à l'écran — ou, quand il n'y a rien à
 * reprendre et quand le compte a choisi un autre « Bandeau principal », la même
 * scène sur cette source (sélection au hasard, titre fixe, « Pour vous » :
 * `useHeroSources`, tv-core `hero/heroSource.ts`).
 *
 * La bande se parcourt vignette par vignette (`useStripIndex`, tv-core
 * `hero/heroStrip.ts`) ; OK reprend la lecture d'une reprise, ouvre la fiche
 * d'une suggestion (`cardPress`) ; OK maintenu ouvre le grand panneau
 * (`cardHold`). Le geste vise la vignette qui a le focus, jamais celle que la
 * scène est encore en train de quitter.
 *
 * Un épisode se montre sous l'art de sa SÉRIE (fond, genres, couleur), chargé
 * par sa fiche (`useMediaItem`, le cache de la page de détail).
 */
export interface HomeHero {
  hero: HeroModel | null;
  /** La scène montre déjà les reprises : la page n'en fait pas une rangée de plus. */
  showsResume: boolean;
  /** Des titres attendent le premier art : l'écran se dit « en chargement ». */
  pending: boolean;
  /** Le premier titre attend son image (bornée) : l'écran se dit encore « en chargement ». */
  imagePending: boolean;
  onPress: (index: number) => void;
  onLongPress: (index: number) => void;
  /** Les titres de la bande : le focus les suit (`useTitleRows`). */
  titles: readonly RowTitle[];
}

export interface HomeHeroActions {
  play: (item: MediaItem) => void;
  detail: (item: MediaItem) => void;
  /** Le grand panneau d'un titre, dans la variante de sa carte : une reprise
   *  en 16:9, sinon une affiche. */
  sheet: (item: MediaItem, variant: "landscape" | "poster") => void;
}

export function useHomeHero(focus: FocusStore, follow: TitleFollow, actions: HomeHeroActions): HomeHero {
  const { t, i18n } = useTranslation();
  const { t: tReco } = useTranslation("reco");
  const language = i18n.language;
  const client = useJellyfinClient();
  const { items, source, recoOf } = useHeroSources();
  const fromResume = source === "resume";
  const titles = useMemo(() => items.map(rowTitleOf), [items]);
  const index = useStripIndex(focus, titles, follow);

  // Les fonds en cache avant leur tour, ceux autour de la vignette visée : le fondu n'attend pas le réseau.
  const { start, end } = heroArtWindow(index, items.length);
  useEffect(() => {
    for (const item of items.slice(start, end)) {
      const uri = backdropUriOf(client, item, SCENE_BACKDROP_WIDTH);
      if (uri) void prefetchImage(uri);
    }
  }, [items, client, start, end]);

  const arts = useHeroArts(items, index);
  // Le titre AFFICHÉ : celui de la vignette dès que son art est là ; sinon le précédent reste.
  const shown = useRef<MediaItem | null>(null);
  shown.current = heroShown(shown.current, items[index] ?? null, items.length, arts.settled);
  const current = shown.current;
  const art = current ? arts.artOf(current) ?? current : null;

  const pixels = useStripPixels();
  const strip = useMemo(() => items.map((item) => stripItemOf(client, item, fromResume, pixels)), [items, client, fromResume, pixels]);
  const hero = useMemo(() => {
    if (!current || !art) return null;
    const reco = source === "reco" ? recoOf.get(current.Id) : undefined;
    return sceneModelOf(client, t, {
      item: current,
      art,
      reason: reco ? recoLeadOf(reco, tReco, language) : undefined,
      press: cardPressOf({ surface: "hero", fromResume }) === "play" ? "play" : "detail",
      strip,
      index,
      language,
    });
  }, [client, t, tReco, language, current, art, fromResume, source, recoOf, strip, index]);

  // Des gestes STABLES, qui lisent l'état du moment.
  const live = useRef({ items, actions, fromResume });
  live.current = { items, actions, fromResume };
  const onPress = useCallback((at: number) => {
    const { items: titles, actions: act, fromResume: resumed } = live.current;
    const item = titles[at];
    if (!item) return;
    if (cardPressOf({ surface: "hero", fromResume: resumed }) === "play") act.play(item);
    else act.detail(item);
  }, []);
  const onLongPress = useCallback((at: number) => {
    const { items: titles, actions: act, fromResume: resumed } = live.current;
    const panel = holdPanelOf({ surface: "hero", fromResume: resumed });
    if (titles[at] && panel?.kind === "media") act.sheet(titles[at], panel.variant);
  }, []);

  // Son image d'abord : sans elle, la scène paraissait vide et l'image tombait après les
  // rangées (tv-core `homeLoading`).
  const imageReady = useHeroImageReady(hero !== null, hero?.backdropUri);

  return {
    hero,
    showsResume: fromResume && items.length > 0,
    // La source du mode n'est pas connue, ou le premier titre attend son art.
    pending: source === null || (items.length > 0 && !hero),
    imagePending: hero !== null && !imageReady,
    onPress,
    onLongPress,
    titles,
  };
}
