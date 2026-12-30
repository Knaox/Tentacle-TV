import { useEffect, useState } from "react";
import {
  GUEST_COLORS_GROUP,
  PROFILES_TILES_GROUP,
  guestColorsEntryKey,
  manageGuardedKeys,
  profileTileKey,
  profilesGuardedKeys,
} from "@tentacle-tv/tv-core";
import type { FocusStore } from "../focus/focusStore";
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
 * `profilesEntryRound` : le pavé remis à zéro y revient à son milieu).
 */
export function useProfilesFocus(store: FocusStore, { entryKey, round }: { entryKey: string | null; round?: string }): void {
  useEffect(() => (entryKey ? store.claim(entryKey) : undefined), [entryKey, round, store]);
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
