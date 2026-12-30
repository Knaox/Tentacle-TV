import { createContext, useCallback, useContext, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, TVFocusGuideView, type View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import {
  NAV_SETTINGS_AFTER_SHOW_ALL,
  NAV_SETTINGS_LOCKED_KEYS,
  SETTINGS_PANEL_GROUP,
  SETTINGS_TABS_GROUP,
  navSettingsRowKey,
  settingsEntryKey,
  settingsTabDelay,
  settingsTabOnFocus,
} from "@tentacle-tv/tv-core";
import type { FocusGroupContainerProps } from "../../../redesign/focus/focusBinding";
import { claimAfterRestore } from "../focus/claimAfterRestore";
import { setFocusLocked } from "../focus/focusLocks";
import { AutoFocusGuide } from "../focus/focusGuides";
import type { FocusStore } from "../focus/focusStore";

/**
 * L'applicateur tvOS des RÉGLAGES — les décisions sont celles de tv-core
 * (`focus/settingsFocus.ts`, `nav/arrange.ts` ; relevé RG-1 à RG-12) ; ce
 * module ne fait que les poser :
 * - la colonne des onglets (`settings:tabs`) est un guide dont la destination
 *   est l'onglet AFFICHÉ ; il descend jusqu'au bas du panneau (GAUCHE depuis
 *   un bouton posé plus bas que le dernier onglet le rencontre encore — sinon
 *   il filait à la navigation) ;
 * - le panneau (`settings:panel`) mémorise : DROITE depuis un onglet y rentre
 *   là où on l'avait laissé ;
 * - Réglages › Navigation : les verrous d'un déplacement, la case rendue
 *   après une annulation ;
 * - passer sur un onglet le MONTRE (`useTabOnFocus`).
 */

const TabDestinationContext = createContext<View[]>([]);

/** Le guide de la colonne : conteneur stable, destination lue dans le contexte. */
function TabsGuide({ style, pointerEvents, children }: FocusGroupContainerProps) {
  const destinations = useContext(TabDestinationContext);
  return (
    <TVFocusGuideView destinations={destinations} style={[style, styles.fullHeight]} pointerEvents={pointerEvents}>
      {children}
    </TVFocusGuideView>
  );
}

const styles = StyleSheet.create({
  fullHeight: { bottom: TV_STAGE.safe.y },
});

export const TabDestinationProvider = TabDestinationContext.Provider;

/** Les guides naissent avec l'écran : un groupe se lie avant son premier rendu. */
export function useSettingsGroups(focus: FocusStore): void {
  useState(() => {
    focus.bind(SETTINGS_TABS_GROUP, { container: TabsGuide });
    focus.bind(SETTINGS_PANEL_GROUP, { container: AutoFocusGuide });
  });
}

/** Le nœud de l'onglet affiché, suivi jusqu'à son montage : la destination de la colonne. */
export function useActiveTabDestination(focus: FocusStore, tab: string): View[] {
  const key = settingsEntryKey(tab);
  const [node, setNode] = useState<View | null>(() => focus.node(key));
  useEffect(() => {
    setNode(focus.node(key));
    return focus.subscribeNodes((changed, mounted) => {
      if (changed === key) setNode(mounted);
    });
  }, [focus, key]);
  return useMemo(() => (node ? [node] : []), [node]);
}

/**
 * Passer sur une rubrique la montre (tv-core `settingsTabOnFocus`), au repos
 * seulement pendant une flèche tenue (`settingsTabDelay`). Entré dans le panneau
 * avant, on garde celui qui est affiché : il ne change jamais sous le focus.
 */
export function useTabOnFocus<T extends string>(focus: FocusStore, shown: T, tabs: readonly T[], show: (tab: T) => void): void {
  const shownRef = useRef(shown);
  shownRef.current = shown;
  useEffect(() => {
    let lastAt: number | null = null;
    let pending: ReturnType<typeof setTimeout> | undefined;
    const unsubscribe = focus.subscribe((key, focused) => {
      if (!focused) return;
      clearTimeout(pending);
      const next = settingsTabOnFocus(key, shownRef.current, tabs);
      if (!next) return;
      const now = Date.now();
      const delay = settingsTabDelay(now, lastAt);
      lastAt = now;
      if (delay === 0) show(next);
      else pending = setTimeout(() => show(next), delay);
    });
    return () => {
      clearTimeout(pending);
      unsubscribe();
    };
  }, [focus, tabs, show]);
}

/** Réglages › Navigation : ce que le déplacement d'une ligne pose sur le focus. */
export function useNavSettingsFocus(focus: FocusStore) {
  /** Pendant un déplacement, rien d'autre que les lignes n'est focalisable. */
  const lockOthers = useCallback((locked: boolean) => {
    for (const key of NAV_SETTINGS_LOCKED_KEYS) setFocusLocked(focus, key, locked);
  }, [focus]);
  /** Retour a annulé le déplacement : le focus revient à la case de départ. */
  const returnToRow = useCallback((slot: number) => claimAfterRestore(focus, navSettingsRowKey(slot)), [focus]);
  /** « Tout afficher » vient de disparaître : son voisin. */
  const leaveShowAll = useCallback(() => {
    focus.claim(NAV_SETTINGS_AFTER_SHOW_ALL);
  }, [focus]);
  return { lockOthers, returnToRow, leaveShowAll };
}
