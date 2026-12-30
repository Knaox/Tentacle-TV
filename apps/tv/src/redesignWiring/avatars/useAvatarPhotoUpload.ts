import { useCallback, useRef } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { FAMILY_KEY, useJellyfinClient, useTentacleConfig, useUserId } from "@tentacle-tv/api-client";
import { accountPhotoPath, type AvatarGalleryTarget } from "@tentacle-tv/tv-core";
import { bumpOwnPhotoVersion } from "../../lib/ownPhotoVersion";
import { TV_FAMILY_LISTING_KEY } from "../profiles/useTvFamilyListing";
import { fetchAvatarPhoto, sendGuestPhoto, withTimeout } from "./avatarSending";
import { ownPhotoQueryKey } from "./ownPhoto";

/**
 * L'ENVOI d'un personnage comme photo (Apple TV, Android TV), selon la cible :
 *
 * - `self` : la photo Jellyfin du sujet de la session, par le proxy
 *   (`POST /Users/{soi}/Images/Primary`, capacité `avatars.devicePhoto`) —
 *   exactement comme une photo importée, elle suit le compte sur tous ses
 *   clients. Puis sa sonde se relit, son portrait change d'adresse, et la
 *   famille de la TV se relit (`TV_FAMILY_LISTING_KEY` : la photo de
 *   « Changer de profil » dans le rail d'une session de profil) ;
 * - `guest` : un invité de la Famille, que le SERVEUR habille (`setGuestPhoto`,
 *   `family.guestPhotos`) — depuis une session de profil de la TV, par le
 *   propriétaire ou un parent (`family.profileManage`) ; c'est le serveur qui
 *   juge le rôle, un refus se dit.
 *
 * L'image et son envoi : `avatarSending`. Un envoi à la fois. Rend vrai si la
 * photo est posée ; tout échec rend faux, et l'écran le dit.
 */
export function useAvatarPhotoUpload(target: AvatarGalleryTarget): (id: string) => Promise<boolean> {
  const client = useJellyfinClient();
  const { storage } = useTentacleConfig();
  const userId = useUserId();
  const queryClient = useQueryClient();
  const inFlight = useRef(false);

  return useCallback(
    async (id: string) => {
      if (inFlight.current) return false;
      inFlight.current = true;
      try {
        const serverUrl = storage.getItem("tentacle_server_url");
        if (target.kind === "guest") {
          await sendGuestPhoto(serverUrl, target.userId, id);
          // La fiche de l'invité (Gérer les profils) se relit avec sa nouvelle photo.
          void queryClient.invalidateQueries({ queryKey: FAMILY_KEY });
        } else {
          if (!userId) return false;
          const photo = await withTimeout(fetchAvatarPhoto(serverUrl, id));
          const response = await withTimeout(
            fetch(accountPhotoPath(client.getBaseUrl(), userId), {
              method: "POST",
              headers: { Authorization: client.getAuthHeader(), "Content-Type": photo.mime },
              body: photo.base64,
            }),
          );
          if (!response.ok) return false;
          bumpOwnPhotoVersion(userId);
          void queryClient.invalidateQueries({ queryKey: ownPhotoQueryKey(userId) });
        }
        // Sous `["family"]` depuis le rail allégé : l'ancienne clé `["tv-profiles"]` ne relisait plus rien,
        // et le rail gardait l'initiale du profil jusqu'à cinq minutes.
        void queryClient.invalidateQueries({ queryKey: TV_FAMILY_LISTING_KEY });
        return true;
      } catch {
        return false;
      } finally {
        inFlight.current = false;
      }
    },
    [client, storage, userId, queryClient, target],
  );
}
