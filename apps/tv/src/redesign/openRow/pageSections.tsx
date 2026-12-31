import { createContext, memo, useCallback, useContext, useMemo, useRef, type ReactNode } from "react";
import Animated, { useAnimatedReaction, useAnimatedStyle, useSharedValue, withSpring, type SharedValue } from "react-native-reanimated";
import { TV_MOTION } from "@tentacle-tv/theme";
import { OPEN_CARD_PAST_OPACITY, OPEN_PASSED } from "@tentacle-tv/tv-core";
import { useCalm } from "../motion/calm";
import { MOTION_ENABLED, motionTo, springOf } from "../motion/motion";

/**
 * Les sections d'une page en rangées, de haut en bas : la scène, la glissière
 * du temps, les rangées. Celle qui a le focus se pose à l'ancrage ; ce qui est
 * AU-DESSUS d'elle s'efface (artefact « Mue TV », `.gone`) — sinon le pied de la
 * rangée quittée resterait en haut de l'écran.
 *
 * La page tient le rang de la section focalisée en valeur partagée : un pas de
 * HAUT ou de BAS ne redessine aucune section. Elle tient aussi la carte OUVERTE :
 * elle ne se ferme que lorsqu'un autre élément de la PAGE prend le focus — la
 * barre ou un volet qui s'ouvrent par-dessus la laissent telle quelle.
 */
interface PageSections {
  at: SharedValue<number>;
  /** Un élément de la page prend le focus. */
  focus(rank: number | undefined, key: string): void;
  /** La carte `key` s'ouvre ; `close` la fermera. */
  opened(key: string, close: () => void): void;
  /** Suit le rang de la section focalisée, hors du rendu (`PageRows`). */
  subscribe(listener: (rank: number) => void): () => void;
}

const SectionsContext = createContext<PageSections | null>(null);

export function PageSectionsProvider({ children }: { children: ReactNode }) {
  const at = useSharedValue(0);
  const current = useRef<number | null>(null);
  const open = useRef<{ key: string; close: () => void } | null>(null);
  const listeners = useRef(new Set<(rank: number) => void>());
  const page = useMemo<PageSections>(
    () => ({
      at,
      focus(rank, key) {
        // Un pas dans la même rangée ne change pas de section : rien à dire à personne.
        if (rank !== undefined && rank !== current.current) {
          current.current = rank;
          at.value = rank;
          listeners.current.forEach((listener) => listener(rank));
        }
        if (!open.current || open.current.key === key) return;
        const { close } = open.current;
        open.current = null;
        close();
      },
      opened(key, close) {
        open.current = { key, close };
      },
      subscribe(listener) {
        const all = listeners.current;
        all.add(listener);
        return () => {
          all.delete(listener);
        };
      },
    }),
    [at],
  );
  return <SectionsContext.Provider value={page}>{children}</SectionsContext.Provider>;
}

/** À appeler, avec sa clé, quand un élément de la section prend le focus ; stable. */
export function useSectionFocus(rank: number | undefined): (focusKey: string) => void {
  const page = useContext(SectionsContext);
  return useCallback((focusKey: string) => page?.focus(rank, focusKey), [page, rank]);
}

/** Le rang de la section focalisée, à chaque prise de focus ; `null` hors d'une page en rangées. */
export function useSectionRanks(): PageSections["subscribe"] | null {
  return useContext(SectionsContext)?.subscribe ?? null;
}

/** Qui ferme la carte ouverte ; `null` hors d'une page en rangées : elle se ferme en perdant le focus. */
export function useOpenedCard(): PageSections["opened"] | null {
  return useContext(SectionsContext)?.opened ?? null;
}

/** Le ressort de la page qui défile : ce qui part avec elle le suit. */
const WITH_PAGE = springOf(TV_MOTION.spring.page);

/** 0 : la section est à l'écran, ou à venir ; 1 : le focus est passé plus bas. `withPage` : au rythme du défilement, au lieu du fondu. */
export function useSectionPassed(rank: number | undefined, withPage = false): SharedValue<number> {
  const at = useContext(SectionsContext)?.at ?? null;
  const reduced = useCalm();
  const passed = useSharedValue(0);
  useAnimatedReaction(
    () => (at !== null && rank !== undefined && at.value > rank ? 1 : 0),
    (next, previous) => {
      if (next === previous) return;
      if (previous !== null && withPage && MOTION_ENABLED && !reduced) passed.value = withSpring(next, WITH_PAGE);
      else passed.value = motionTo(next, previous === null ? 0 : OPEN_PASSED.fadeMs, reduced);
    },
    [at, rank, reduced, withPage],
  );
  return passed;
}

/**
 * Le contenu d'une section qui s'efface une fois passée. Le fondu fini, elle est
 * poussée hors de l'écran et reprend son opacité : aucune passe hors écran ne
 * reste derrière lui. Jamais à zéro pendant qu'il dure : tvOS ne focaliserait
 * plus ses cartes (HAUT ne les trouverait pas). Et jamais un groupe composé à
 * part, même le temps du fondu : chaque image porte l'opacité.
 */
export const PassedSection = memo(function PassedSection({ rank, children }: { rank: number | undefined; children: ReactNode }) {
  const passed = useSectionPassed(rank);
  const style = useAnimatedStyle(() =>
    passed.value >= 1
      ? { opacity: 1, transform: [{ translateY: -OPEN_PASSED.shift }] }
      : { opacity: Math.max(OPEN_CARD_PAST_OPACITY, 1 - passed.value), transform: [{ translateY: 0 }] },
  );
  return <Animated.View collapsable={false} needsOffscreenAlphaCompositing={false} style={style}>{children}</Animated.View>;
});
