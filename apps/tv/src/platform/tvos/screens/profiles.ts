import { useEffect, useRef, useState } from "react";
import {
  GUEST_COLORS_GROUP,
  PROFILES_ARRIVAL_MS,
  PROFILES_TILES_GROUP,
  guestColorsEntryKey,
  isPickerEntry,
  manageGuardedKeys,
  profileTileKey,
  profilesGuardedKeys,
  profilesHeldKeys,
} from "@tentacle-tv/tv-core";
import { FOCUS_LOCKED, setFocusLocked } from "../focus/focusLocks";
import type { FocusExtras, FocusStore } from "../focus/focusStore";
import { useSectionEntry } from "../focus/sectionEntry";

/**
 * L'applicateur tvOS des PROFILS (Famille) — « Qui regarde ? », le pavé du
 * code PIN, « Gérer les profils ». Les décisions sont celles de tv-core
 * (`focus/profilesFocus.ts`, `nav/profilesBack.ts`) ; ce module ne fait que
 * les poser : la garde du clic fantôme, et l'entrée réclamée. HAUT / BAS d'une rangée à l'autre :
 * les SECTIONS des vues (`FocusSection`), la règle commune des autres pages
 * (tv-core `focus/sections`, au plus proche) — plus de guides qui mémorisent.
 */

/** Les liaisons naissent avec l'écran, avant son premier rendu. */
export function useProfilesGroups(store: FocusStore): void {
  useState(() => {
    // La page change sous un OK encore enfoncé : seul l'OK commencé sur une cible y vaut.
    for (const key of profilesGuardedKeys()) store.bind(key, { phantomPressGuard: true });
  });
}

/**
 * L'entrée, réclamée à chaque changement de clé et de tour (`round`, tv-core
 * `profilesEntryRound` : le pavé remis à zéro y revient à son milieu). Sur la
 * rangée, elle a mieux : son ARRIVÉE (`useRowArrival`).
 */
export function useProfilesFocus(store: FocusStore, { entryKey, round }: { entryKey: string | null; round?: string }): void {
  useRowArrival(store, entryKey);
  useEffect(() => (entryKey ? store.claim(entryKey) : undefined), [entryKey, round, store]);
}

const GUARDED: FocusExtras = { phantomPressGuard: true };
const HELD: FocusExtras = { ...GUARDED, ...FOCUS_LOCKED };
const PREFERRED: FocusExtras = { ...GUARDED, native: { hasTVPreferredFocus: true } };

/** Rend une cible à l'utilisateur, sur son nœud et dans sa liaison ; sa garde du clic fantôme reste. */
function release(store: FocusStore, key: string): void {
  setFocusLocked(store, key, false);
  store.bind(key, GUARDED);
}

interface RowArrival {
  /** La clé qui demande le focus en se montant. */
  preferred: string | null;
  /** Les boutons qui ne se prennent pas encore. */
  held: readonly string[];
  timer: ReturnType<typeof setTimeout> | null;
}

/**
 * L'arrivée sur la rangée, posée AVANT le rendu de ses cibles : l'entrée demande
 * le focus dès son montage, et les boutons du haut ne se prennent pas (tv-core
 * `profilesHeldKeys`). La réclamation ne suffisait pas : tvOS donnait le focus à
 * la case, et la réclamation le lui reprenait — quand elle aboutissait.
 */
function useRowArrival(store: FocusStore, entryKey: string | null): void {
  const current = useRef<RowArrival | null>(null);
  const onRow = isPickerEntry(entryKey);
  const wasOnRow = useRef(false);
  if (onRow && !wasOnRow.current) current.current = { preferred: null, held: [], timer: null };
  if (!onRow && current.current) end(store, current);
  wasOnRow.current = onRow;

  const arrival = current.current;
  if (arrival && arrival.timer === null && arrival.preferred !== entryKey) {
    const held = profilesHeldKeys(entryKey);
    for (const key of arrival.held) if (!held.includes(key)) release(store, key);
    for (const key of held) store.bind(key, HELD);
    if (arrival.preferred) store.bind(arrival.preferred, GUARDED);
    if (entryKey) store.bind(entryKey, PREFERRED);
    arrival.held = held;
    arrival.preferred = entryKey;
  }

  useEffect(
    () =>
      store.subscribe((key, focused) => {
        const live = current.current;
        // Un portrait, ou l'entrée : la page est prise. Elle lâche sa préférence tout de suite, les boutons un peu après.
        if (!focused || !live || live.timer !== null || !isPickerEntry(key)) return;
        if (live.preferred) store.bind(live.preferred, GUARDED);
        live.timer = setTimeout(() => end(store, current), PROFILES_ARRIVAL_MS);
      }),
    [store],
  );
  useEffect(() => () => {
    if (current.current?.timer) clearTimeout(current.current.timer);
  }, []);
}

function end(store: FocusStore, current: { current: RowArrival | null }): void {
  const arrival = current.current;
  current.current = null;
  if (!arrival) return;
  if (arrival.timer) clearTimeout(arrival.timer);
  for (const key of arrival.held) release(store, key);
  if (arrival.preferred) store.bind(arrival.preferred, GUARDED);
}

/** « Qui regarde ? » : BAS depuis les boutons du haut rend le profil qu'on avait quitté, `index`. */
export function useProfilesTilesEntry(store: FocusStore, index: number): void {
  useSectionEntry(store, PROFILES_TILES_GROUP, profileTileKey(index));
}

/** « Gérer les profils » : la garde du clic fantôme ; son entrée (`useManageFocus`). */
export function useManageGroups(store: FocusStore): void {
  useState(() => {
    for (const key of manageGuardedKeys()) store.bind(key, { phantomPressGuard: true });
  });
}

export function useManageFocus(store: FocusStore, entryKey: string | null): void {
  useEffect(() => (entryKey ? store.claim(entryKey) : undefined), [entryKey, store]);
}

/** La rangée des couleurs d'un invité entre par la couleur choisie (tv-core `guestColorsEntryKey`). */
export function useGuestColorsEntry(store: FocusStore, selected: string | null): void {
  useSectionEntry(store, GUEST_COLORS_GROUP, selected ? guestColorsEntryKey(selected) : null);
}
