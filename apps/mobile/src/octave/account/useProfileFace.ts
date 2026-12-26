/**
 * Octave (mobile) — le VISAGE du profil en cours (`tentacle_user`, personnel ou de profil) : sa photo Jellyfin,
 * relue sous les yeux après un envoi, la copie locale hors ligne ou quand Jellyfin ne la rend
 * pas, sinon l'initiale sur la couleur du profil — les mêmes sources que l'avatar du profil de Tentacle.
 */

import { useCallback, useMemo, useState } from "react";
import { profilePhotoUrl } from "@/auth/storedUser";
import { useJellyfinBase } from "@/session/useAppSession";
import { useStoredUser } from "@/auth/useStoredUser";
import { useCachedPhotoRepair } from "@/avatars/useCachedPhotoRepair";
import { useAccountFaceStops } from "@/family/face/useAccountFaceStops";
import { cachedAvatarUri } from "@/offline/avatarCache";
import { useOfflineMode } from "@/offline/useOfflineMode";

export interface ProfileFace {
  name: string;
  initial: string;
  /** L'image à montrer ; null : l'initiale. */
  uri: string | null;
  /** Les arrêts du dégradé de l'initiale (couleur du profil) ; null : le dégradé de la marque. */
  stops: readonly string[] | null;
  /** L'image n'a pas pu se charger (l'initiale ou la copie locale la remplace). */
  onError: () => void;
  /** À poser sur l'`<Image>` : la réparation d'une photo gardée tronquée (`useCachedPhotoRepair`). */
  imageKey: string;
  onLoad: () => void;
}

export function useProfileFace(): ProfileFace {
  const user = useStoredUser();
  const offline = useOfflineMode();
  const faceStops = useAccountFaceStops();
  const [failed, setFailed] = useState<string | null>(null);

  const jellyfinBase = useJellyfinBase();
  const userId = user?.Id ?? null;
  const storedTag = user?.PrimaryImageTag ?? null;
  const photo = userId ? profilePhotoUrl(jellyfinBase, userId, storedTag) : null;
  const fallback = offline || (photo !== null && failed === photo);
  // La copie de l'étiquette STOCKÉE : celle d'une photo changée ou retirée n'existe pas.
  const cached = useMemo(() => (userId && fallback ? cachedAvatarUri(userId, storedTag) : null), [userId, storedTag, fallback]);
  const onError = useCallback(() => {
    if (!fallback) setFailed(photo);
  }, [fallback, photo]);

  const repair = useCachedPhotoRepair(fallback ? null : photo);

  const name = user?.Name ?? "";
  return {
    name,
    initial: name.charAt(0).toUpperCase(),
    uri: fallback ? cached : photo,
    stops: faceStops,
    onError,
    imageKey: repair.key,
    onLoad: repair.onLoad,
  };
}
