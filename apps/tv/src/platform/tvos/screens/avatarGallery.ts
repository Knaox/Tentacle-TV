import { useEffect, useState } from "react";
import type { AvatarCharacter } from "@tentacle-tv/shared";
import { avatarGalleryGuardedKeys } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../focus/focusStore";

/**
 * L'applicateur de la GALERIE DES AVATARS (Apple TV ; Android TV par les
 * variantes `.android` du focus) — les décisions sont celles de tv-core
 * (`avatars/avatarGallery.ts`) ; ce module ne fait que les poser : la garde du
 * clic fantôme et l'entrée de la page. HAUT et BAS d'une ligne à l'autre : la
 * règle commune des sections (`FocusSection`), au plus proche.
 */

/** Les liaisons naissent avec l'écran, avant son premier rendu. */
export function useAvatarGalleryGroups(store: FocusStore, rows: readonly (readonly AvatarCharacter[])[]): void {
  useState(() => {
    // La page paraît sous l'OK qui l'a ouverte : seul un OK commencé sur une de ses cibles y vaut.
    for (const key of avatarGalleryGuardedKeys(rows)) store.bind(key, { phantomPressGuard: true });
  });
}

/** L'entrée de la page, réclamée une fois montée. */
export function useAvatarGalleryEntry(store: FocusStore, entryKey: string | null): void {
  useEffect(() => (entryKey ? store.claim(entryKey) : undefined), [entryKey, store]);
}
