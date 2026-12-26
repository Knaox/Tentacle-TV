/**
 * LE VISAGE du compte ou du profil en cours, partout où il paraît : un seul crochet. Hors ligne, la copie gardée sur
 * l'appareil : perdre son visage au premier tunnel donne l'impression d'être déconnecté.
 */
import { useMemo } from "react";
import type { WhoFace } from "@tentacle-tv/core/generated/WhoFace";
import { useStoredUser } from "@/auth/useStoredUser";
import { cachedAvatarUri } from "@/offline/avatarCache";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useWhoOffer } from "../who/useWhoOffer";

export function useMyFace(): WhoFace | null {
  const offered = useWhoOffer()?.face ?? null;
  const user = useStoredUser();
  const offline = useOfflineMode();
  return useMemo(() => {
    if (!user) return null;
    // Le nom et l'étiquette gardés suffisent en attendant le moteur : jamais un rond vide à l'ouverture.
    const known = offered?.userId === user.Id ? offered : null;
    const kept = offline ? cachedAvatarUri(user.Id, user.PrimaryImageTag ?? null) : null;
    return {
      userId: user.Id, name: known?.name ?? user.Name ?? "", photoUrl: offline ? kept : known?.photoUrl ?? null,
      colorStops: known?.colorStops ?? null, guest: known?.guest ?? false,
    };
  }, [user, offered, offline]);
}
