import { useCallback, useEffect, useRef, useState } from "react";
import {
  LIBRARY_EMPTY_ACTION,
  LIBRARY_EMPTY_GROUP,
  LIBRARY_FILTERS_GROUP,
  SHEET_APPLY_KEY,
  SHEET_FOOTER_GROUP,
  filterFocusAfterClearAll,
  filterPillKey,
  isLibraryEmptyKey,
  isNavKey,
  isSheetFooterKey,
  libraryClaimAfterLoad,
  libraryClaimWall,
  libraryFocusMoved,
  filterSheetFocusKeys,
  GENRE_HOLD_KEY,
  genreClaim,
  type FilterSheetShape,
} from "@tentacle-tv/tv-core";
import { createEntryGuide } from "../focus/entryGuide";
import { AutoFocusGuide } from "../focus/focusGuides";
import { setFocusLocked } from "../focus/focusLocks";
import type { FocusStore } from "../focus/focusStore";
import { useChoiceEntry } from "../panels/useChoiceEntry";

/**
 * L'applicateur tvOS de la BIBLIOTHÈQUE — les décisions sont celles de
 * tv-core (`focus/libraryFocus.ts`, relevé BI-1 à BI-12) ; ce module ne fait
 * que les poser : les guides des pastilles, du vide et du pied des volets, les
 * réclamations (première affiche après le premier chargement, pastille rendue),
 * le verrou d'entrée des volets en Modal (`useChoiceEntry`, règle de T6).
 */

/** La barre de filtres (qui mémorise) et le vide des filtres trop serrés (BAS y entre par « Tout effacer »). */
export function useLibraryGroups(focus: FocusStore): void {
  useState(() => {
    focus.bind(LIBRARY_FILTERS_GROUP, { container: AutoFocusGuide });
    focus.bind(LIBRARY_EMPTY_GROUP, { container: createEntryGuide(focus, { owns: isLibraryEmptyKey, fallback: () => LIBRARY_EMPTY_ACTION }) });
    return true;
  });
}

/**
 * Premier chargement : la pastille de tête a tenu le focus ; les affiches
 * arrivées, la première le reprend — si personne n'a bougé entre-temps.
 */
export function useLibraryLoadReprise(focus: FocusStore, state: { loading: boolean; items: number }, first?: string): void {
  const moved = useRef(false);
  useEffect(() => focus.subscribe((key, focused) => {
    if (focused && libraryFocusMoved(key, isNavKey(key))) moved.current = true;
  }), [focus]);
  const { loading, items } = state;
  useEffect(() => {
    const target = libraryClaimAfterLoad({ loading, items, moved: moved.current, focusedKey: focus.focusedKey() }, first);
    return target ? focus.claim(target) : undefined;
  }, [loading, items, focus, first]);
}

/** « Ranger par » › Couleur, choisi à l'instant : la première affiche du mur prend le focus, une fois le volet parti. */
export function useWallReprise(focus: FocusStore, state: { rainbow: boolean; ready: boolean }): void {
  const { rainbow, ready } = state;
  const was = useRef(rainbow);
  const chosen = useRef(false);
  if (was.current !== rainbow) {
    was.current = rainbow;
    chosen.current = rainbow;
  }
  useEffect(() => {
    if (!ready || !chosen.current) return undefined;
    chosen.current = false;
    const take = () => {
      const target = libraryClaimWall({ chosen: true, ready, focusedKey: focus.focusedKey() });
      if (target) focus.claim(target);
      return target !== null;
    };
    if (take()) return undefined;
    // Le volet vient de se retirer : la pastille n'a pas encore repris le focus. Son arrivée décide.
    const stop = focus.subscribe((_key, focused) => {
      if (!focused) return;
      stop();
      take();
    });
    return stop;
  }, [ready, rainbow, focus]);
}

/** « Parcourir un genre » : les affiches arrivées, la première reprend le focus que « Trier » tenait. */
export function useGenreReprise(focus: FocusStore, state: { stopped: boolean; items: number }): void {
  const moved = useRef(false);
  useEffect(() => focus.subscribe((key, focused) => {
    if (focused && key !== GENRE_HOLD_KEY && !isNavKey(key)) moved.current = true;
  }), [focus]);
  const { stopped, items } = state;
  useEffect(() => {
    const target = genreClaim({ stopped, items, moved: moved.current, focusedKey: focus.focusedKey() });
    return target ? focus.claim(target) : undefined;
  }, [stopped, items, focus]);
}

/** « Tout effacer » depuis le vide des filtres trop serrés : la première carte revenue. À appeler AVANT d'effacer. */
export function useClearAllFocus(focus: FocusStore): (first?: string) => void {
  return useCallback((first?: string) => {
    const target = filterFocusAfterClearAll(focus.focusedKey(), first);
    if (target) focus.claim(target);
  }, [focus]);
}

const NO_KEYS: string[] = [];

/**
 * Le focus d'un volet ouvert : son pied (BAS y entre par « Voir N titres »), son
 * entrée — seule focalisable à l'ouverture, une Modal n'honorant aucune
 * préférence —, et la pastille rendue une fois le volet effacé. `behind` : le
 * volet « Filtrer » quand la liste d'un critère le couvre — aucune de ses lignes
 * ne prend le focus d'ici là.
 */
export function useFilterSheetFocus(focus: FocusStore, sheet: FilterSheetShape | null, behind: FilterSheetShape | null, entryKey: string | null) {
  // Le pied du volet, lié avant son premier rendu.
  useState(() => focus.bind(SHEET_FOOTER_GROUP, { container: createEntryGuide(focus, { owns: isSheetFooterKey, fallback: () => SHEET_APPLY_KEY }) }));
  const covered = behind !== null;
  const under = useRef<readonly string[]>(NO_KEYS);
  if (behind) under.current = filterSheetFocusKeys(behind);
  const wasCovered = useRef(false);
  // Pendant le RENDU, avant que la liste ne se rende (comme `useChoiceEntry`).
  if (covered !== wasCovered.current) {
    wasCovered.current = covered;
    for (const key of under.current) setFocusLocked(focus, key, covered);
  }
  useChoiceEntry(focus, sheet ? filterSheetFocusKeys(sheet) : NO_KEYS, entryKey);
  const returnToPill = useCallback((filter: string) => {
    focus.claim(filterPillKey(filter));
  }, [focus]);
  return { returnToPill };
}
