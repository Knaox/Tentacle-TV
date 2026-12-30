import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  canOpenRailMenu, railMenuEffect, railMenuModel, railMenuReturnOnClose, railMenuReturnOnFocus, railMenuReturnTarget,
  type RailMenuAction, type RailMenuModel, type RailMenuReturn,
} from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useNavCatalog } from "./useNavCatalog";

/**
 * ORGANISER la barre à la télécommande — le câblage : les règles sont dans
 * tv-core (`nav/railMenu`), on les applique au magasin d'épinglage et au focus.
 *
 * L'appui maintenu sur une entrée organisable ouvre son menu (`NavMenuModal`) :
 * Monter, Descendre, Masquer, Réglages de la navigation. Monter / Descendre
 * enregistrent et laissent le menu ouvert ; à la fermeture, tvOS rend le focus
 * à la CASE qui l'avait, et le premier focus rendu à la barre est redirigé vers
 * l'entrée du menu.
 */

export type NavMenuAction = RailMenuAction;
export type NavMenuModel = RailMenuModel;

export interface RailArrange {
  heldKey: string | null;
  menu: NavMenuModel | null;
  openMenu: (key: string) => void;
  closeMenu: () => void;
  runMenuAction: (action: NavMenuAction) => void;
  /** La case que le focus doit retrouver, menu retiré (`railMenuReturnTarget`), relue à l'appel. */
  menuReturnKey: () => string | null;
}

export function useRailArrange(focus: FocusStore, onOpenSettings: () => void): RailArrange {
  const catalog = useNavCatalog();
  const catalogRef = useRef(catalog);
  catalogRef.current = catalog;
  const [heldKey, setHeldKey] = useState<string | null>(null);
  const heldRef = useRef(heldKey);
  heldRef.current = heldKey;
  const settingsRef = useRef(onOpenSettings);
  settingsRef.current = onOpenSettings;
  /** L'entrée que le focus doit retrouver quand tvOS le rend à la barre, menu fermé. */
  const returnTo = useRef<RailMenuReturn | null>(null);

  const menu = useMemo(() => railMenuModel(catalog.entries, heldKey), [heldKey, catalog]);

  const openMenu = useCallback((key: string) => {
    if (canOpenRailMenu(key)) setHeldKey(key);
  }, []);
  const closeMenu = useCallback(() => {
    returnTo.current = railMenuReturnOnClose(heldRef.current, Date.now());
    setHeldKey(null);
  }, []);

  const runMenuAction = useCallback((action: NavMenuAction) => {
    const key = heldRef.current;
    if (!key) return;
    const { keys, pinning } = catalogRef.current;
    const effect = railMenuEffect(action, key, keys, pinning.isHidden);
    if (effect.kind === "reorder") {
      pinning.setOrder(effect.order);
      return;
    }
    if (effect.kind === "hide") pinning.toggle(effect.key);
    else settingsRef.current();
    setHeldKey(null);
  }, []);

  // Menu fermé : le premier focus que tvOS rend à la barre va à l'entrée du menu.
  useEffect(
    () =>
      focus.subscribe((key, focused) => {
        if (!focused) return;
        const outcome = railMenuReturnOnFocus(returnTo.current, key, Date.now());
        if (!outcome.consume) return;
        returnTo.current = null;
        if (outcome.claim) focus.claim(outcome.claim);
      }),
    [focus],
  );

  const menuReturnKey = useCallback(() => railMenuReturnTarget(returnTo.current, Date.now()), []);

  return { heldKey, menu, openMenu, closeMenu, runMenuAction, menuReturnKey };
}
