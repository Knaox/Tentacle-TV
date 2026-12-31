/**
 * Octave mobile — le CŒUR d'un album, d'un artiste ou d'une playlist : son état (`octave.collectionMenu`), et le geste
 * (`octave.shelfToggle`), qui se voit aussitôt partout ; un refus le défait et le dit. `null` là où le serveur ne garde pas ce
 * favori. Hors ligne, l'état gardé se montre, et le geste dit qu'il attend le réseau.
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { useCoreQuery, type MusicShelfSubject } from "@tentacle-tv/api-client";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { haptic } from "@/utils/haptics";
import { setHeart, useHeart } from "../gestures/hearts";
import { octaveAsk } from "../gestures/octaveAsk";
import { showNotice } from "../pages/env/notices";
import { subjectAsked, subjectHasMenu, subjectHeartKey, subjectName } from "./collectionSubject";

export interface FavoriteGesture { on: boolean; label: string; toggle: () => void }

/** Poser ou retirer ce favori. `t` : l'espace `musicFavorites`. */
export async function toggleFavorite(subject: MusicShelfSubject, on: boolean, t: TFunction): Promise<void> {
  const key = subjectHeartKey(subject);
  setHeart(key, on);
  const kept = await octaveAsk({ type: "shelfToggle", subject: subjectAsked(subject), favorite: on });
  if (kept === null) {
    setHeart(key, !on);
    showNotice("error", t("failed"));
  } else showNotice("success", t(on ? "added" : "removed", { name: subjectName(subject) }));
}

export function useFavoriteGesture(subject: MusicShelfSubject | null): FavoriteGesture | null {
  const { t } = useTranslation("musicFavorites");
  const { t: to } = useTranslation("musicOffline");
  const offline = useOfflineMode();
  const flagged = subject ? flagOf(subject) : undefined;
  // Un élément qui ne porte pas son favori (venu d'une extension) : le moteur le cherche parmi ceux du compte.
  const menu = useCoreQuery(subject && flagged === undefined && subjectHasMenu(subject) ? { domain: "octave", type: "collectionMenu", subject: subjectAsked(subject), place: ELSEWHERE } : null);
  const favorite = flagged ?? menu.data?.favorite ?? undefined;
  const offered = subject !== null && favorite !== undefined && subjectHasMenu(subject);
  const on = useHeart(subject ? subjectHeartKey(subject) : "", !!favorite);
  const toggle = useCallback(() => {
    if (!subject) return;
    if (offline) return showNotice("info", to("view.offlineHint"));
    haptic(on ? "tap" : "success");
    void toggleFavorite(subject, !on, t);
  }, [offline, on, subject, t, to]);
  return useMemo(() => (offered ? { on, label: t(on ? "actions.unfavorite" : "actions.favorite"), toggle } : null), [offered, on, t, toggle]);
}

/** Hors de la bibliothèque : l'ordre d'une rubrique ne s'y règle pas. */
export const ELSEWHERE = { ordered: false, atTop: false, canReorder: false } as const;

function flagOf({ section, item }: MusicShelfSubject): boolean | undefined {
  if (section !== "playlists") return item.favorite;
  return item.kind === "library" ? item.playlist.favorite : undefined;
}
