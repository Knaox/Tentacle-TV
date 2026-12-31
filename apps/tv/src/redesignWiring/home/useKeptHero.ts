import { useEffect, useMemo } from "react";
import { useUserId, type RecoRowItem } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { HERO_KEPT_STORAGE_KEY, heroKeeps, readKeptHero, writeKeptHero, type KeptHero } from "@tentacle-tv/tv-core";
import { tvStorage } from "../../storage/RNStorageAdapter";

/** Les derniers titres du bandeau gardés sur cette télé pour ce profil et ce choix (tv-core `hero/heroKept.ts`) ; lus une fois par choix. */
export function useKeptHero(choice: string | null): KeptHero<MediaItem, RecoRowItem> | null {
  const userId = useUserId();
  return useMemo(() => {
    try {
      return readKeptHero<MediaItem, RecoRowItem>(tvStorage.getItem(HERO_KEPT_STORAGE_KEY), userId, choice);
    } catch {
      return null;
    }
  }, [userId, choice]);
}

/** Garde les titres que le serveur vient de donner pour ce choix, montrés ou non : ils s'afficheront à la prochaine ouverture. */
export function useKeepHero(choice: string | null, items: readonly MediaItem[], recoOf: ReadonlyMap<string, RecoRowItem>): void {
  const userId = useUserId();
  useEffect(() => {
    if (!userId || !heroKeeps(choice) || items.length === 0) return;
    const recos = items.flatMap(({ Id }) => recoOf.get(Id) ?? []);
    try {
      tvStorage.setItem(HERO_KEPT_STORAGE_KEY, writeKeptHero(tvStorage.getItem(HERO_KEPT_STORAGE_KEY), userId, { choice, items, recos }));
    } catch {
      // Un stockage plein : la prochaine ouverture attendra le serveur, comme avant.
    }
  }, [userId, choice, items, recoOf]);
}
