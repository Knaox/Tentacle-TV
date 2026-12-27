/**
 * Octave (mobile) — le DÉFILEMENT d'une page du mode, à brancher sur `MusicScroll`, `MusicList` ou une liste animée à soi :
 * - `scrollY` (fil d'interface) pour l'en-tête ;
 * - la COQUILLE de l'app (`useScreenScroll`) : la barre se replie en descendant, une page en haut se tire pour se refermer, et
 *   l'onglet retouché remonte (par `ref`) ;
 * - la PAGE GARDÉE : le défilement se mémorise à la fin d'un geste, et se rejoue une fois au lancement en Octave sur la page
 *   où l'on était. Les marges sont à la page (`usePageRoom`).
 */

import { useCallback, useMemo } from "react";
import { usePathname } from "expo-router";
import { runOnJS, useAnimatedScrollHandler, useComposedEventHandler, type SharedValue } from "react-native-reanimated";
import { useScreenScroll } from "@/kit/navigation/useScreenScroll";
import { rememberOctaveScroll, takeLaunchScroll } from "../cache/octavePageStore";

export interface OctavePageScroll {
  ref: ReturnType<typeof useScreenScroll>["ref"];
  scrollY: SharedValue<number>;
  /** Pour une liste qui a déjà son gestionnaire (`ReorderList`) : à composer avec le sien. */
  handlers: ReturnType<typeof useAnimatedScrollHandler>[];
  /** À étaler sur la liste animée. */
  scrollProps: {
    onScroll: ReturnType<typeof useScreenScroll>["onScroll"];
    scrollEventThrottle: number;
    contentOffset?: { x: number; y: number };
    contentInsetAdjustmentBehavior: "never";
  };
}

/** Le doigt pose la page en mouvement (`onMove`), son arrêt (`onSettle`) : le préchargement des albums visibles. */
export interface PageScrollMotion {
  onMove(): void;
  onSettle(): void;
}

const STILL: PageScrollMotion = { onMove: () => undefined, onSettle: () => undefined };

export function useOctavePageScroll(motion: PageScrollMotion = STILL): OctavePageScroll {
  const { ref, scrollY, onScroll: follow } = useScreenScroll();
  const pathname = usePathname();
  // Lu une fois au montage : le défilement gardé ne vaut que pour le premier rendu de la page gardée.
  const initial = useMemo(() => takeLaunchScroll(pathname), [pathname]);
  const { onMove, onSettle } = motion;
  const remember = useCallback(
    (y: number) => {
      rememberOctaveScroll(pathname, y);
      onSettle();
    },
    [pathname, onSettle],
  );
  const settle = useAnimatedScrollHandler({
    onBeginDrag: () => {
      runOnJS(onMove)();
    },
    onMomentumBegin: () => {
      runOnJS(onMove)();
    },
    onEndDrag: (e) => {
      runOnJS(remember)(e.contentOffset.y);
    },
    onMomentumEnd: (e) => {
      runOnJS(remember)(e.contentOffset.y);
    },
  });
  const onScroll = useComposedEventHandler([follow, settle]) as unknown as typeof follow;
  return {
    ref,
    scrollY,
    handlers: [follow, settle],
    scrollProps: {
      onScroll,
      scrollEventThrottle: 16,
      contentOffset: initial !== null ? { x: 0, y: initial } : undefined,
      contentInsetAdjustmentBehavior: "never",
    },
  };
}
