/**
 * Octave mobile — le CŒUR d'un album, d'un artiste ou d'une playlist : l'état, et le geste partagé (`useToggleShelfFavorite`) qui
 * se voit aussitôt partout ; un refus le défait et le dit. `null` là où le serveur ne garde pas ce favori. Hors ligne, l'état
 * gardé se montre, et le geste dit qu'il attend le réseau.
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { shelfFavoriteOf, useMusicShelves, useToggleShelfFavorite, type MusicShelfSubject } from "@tentacle-tv/api-client";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { haptic } from "@/utils/haptics";
import { showNotice } from "../pages/env/notices";
import { hasCollectionActions } from "./collectionEligibility";
import { subjectName } from "./collectionSubject";

export interface FavoriteGesture { on: boolean; label: string; toggle: () => void }

export function useFavoriteGesture(subject: MusicShelfSubject | null): FavoriteGesture | null {
  const { t } = useTranslation("musicFavorites");
  const { t: to } = useTranslation("musicOffline");
  const offline = useOfflineMode();
  const { arranged: capable, shelves } = useMusicShelves();
  const { mutate } = useToggleShelfFavorite();
  const favorite = subject ? shelfFavoriteOf(subject, shelves, capable) : undefined;
  const offered = subject !== null && favorite !== undefined && hasCollectionActions(subject, capable);
  const on = !!favorite;
  const toggle = useCallback(() => {
    if (!subject) return;
    if (offline) return showNotice("info", to("view.offlineHint"));
    haptic(on ? "tap" : "success");
    const name = subjectName(subject);
    mutate({ subject, favorite: !on }, {
      onSuccess: () => showNotice("success", t(on ? "removed" : "added", { name })),
      onError: () => showNotice("error", t("failed")),
    });
  }, [mutate, offline, on, subject, t, to]);
  return useMemo(() => (offered ? { on, label: t(on ? "actions.unfavorite" : "actions.favorite"), toggle } : null), [offered, on, t, toggle]);
}
