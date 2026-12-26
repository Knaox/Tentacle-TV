import { useCallback, useMemo } from "react";
import { useFocusEffect } from "expo-router";
import { useScreenScroll } from "@/kit/navigation/useScreenScroll";
import { FOLD } from "@/kit/shell/foldRule";
import { useShellMotion, useShellVeil, type ShellVeil } from "@/kit/shell/ShellMotion";
import { setShell } from "@/kit/shell/shellStore";
import type { SharedValue } from "react-native-reanimated";

/**
 * Ce que les écrans d'aujourd'hui lisent de la coquille, tant qu'ils ne sont pas refaits. Tout vit dans
 * `kit/shell` ; un écran neuf prend `ScreenScroll` et `useShellInsets`.
 *
 * Les seuils du repli que lit aussi le script des pages d'extension (`pluginScrollChromeScript`) :
 * une page dans sa WebView se replie comme un onglet.
 */
export const SCROLL_CHROME_TUNING = { showNearTop: FOLD.alwaysAbove, delta: 12, durationMs: 420 } as const;

/** Le voile du chrome : une page d'extension affiche une surface modale (sa fiche, une feuille de filtres). */
export type ChromeVeil = ShellVeil;

export function useChromeVeil(): ChromeVeil | null {
  return useShellVeil();
}

/** 0 (barre dépliée) à 1 (repliée), sur le fil d'interface. */
export function useScrollChromeValue(): SharedValue<number> | null {
  return useShellMotion()?.collapsed ?? null;
}

/**
 * Le défilement d'un écran d'onglet : la barre se replie, l'en-tête se voile, tirer pour refermer. `ref` sur la
 * `ScrollView` : retoucher l'onglet remonte la page en haut.
 */
export function useScrollChrome() {
  const { ref, onScroll } = useScreenScroll();
  return { ref, onScroll };
}

/** Le même, pour une liste qui remonte par ses propres moyens. */
export function useScrollChromeHandler() {
  return useScreenScroll().onScroll;
}

const setFolded = (folded: boolean) => setShell({ folded });

/** Un écran qui ne défile pas lui-même (WebView) : il arrive avec sa barre dépliée. */
export function useExpandChromeOnFocus(): void {
  useFocusEffect(useCallback(() => setFolded(false), []));
}

/** Le repli dit de l'extérieur : la page d'une extension compte elle-même, dans sa WebView. */
export function useScrollChromeSetter(): ((collapsed: boolean) => void) | null {
  const inside = useShellMotion() !== null;
  return useMemo(() => (inside ? setFolded : null), [inside]);
}
