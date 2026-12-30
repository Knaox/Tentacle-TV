import { useCallback, useEffect, useRef, useState } from "react";
import { Image } from "react-native";
import { useQueryClient } from "@tanstack/react-query";
import { FAMILY_KEY, useTentacleConfig } from "@tentacle-tv/api-client";
import { trimTrailingSlashes } from "@tentacle-tv/shared";
import { WORN_PHOTO_QUERY, accountPhotoPath, avatarImageUrl, drawGuestCharacter, shuffledTroupe } from "@tentacle-tv/tv-core";
import { TV_FAMILY_LISTING_KEY } from "../profiles/useTvFamilyListing";
import { sendGuestPhoto, withTimeout } from "./avatarSending";
import { useGuestPhotoCapable } from "./useGuestPhotoCapable";

/** Un personnage prêt à être porté. */
export interface GuestCharacter {
  id: string;
  uri: string;
}

/** Un profil de la famille, et l'étiquette de sa photo. */
interface FamilyPhoto {
  userId: string;
  imageTag: string | null;
}

/** Au-delà, une photo ne se pèse pas : le tirage n'attend pas un serveur lent. */
const WEIGH_TIMEOUT_MS = 4_000;
/** La création attend au plus ceci sa photo : la liste paraît alors avec elle, d'ordinaire. */
const DRESS_HOLD_MS = 4_000;

/** Le poids d'une image, par adresse : l'étiquette est dans l'adresse, une photo changée en est une autre. */
const weights = new Map<string, number>();

async function weigh(url: string | null): Promise<number | null> {
  if (!url) return null;
  const known = weights.get(url);
  if (known !== undefined) return known;
  try {
    const response = await withTimeout(fetch(url), WEIGH_TIMEOUT_MS);
    if (!response.ok) return null;
    const { size } = await response.blob();
    weights.set(url, size);
    return size;
  } catch {
    return null;
  }
}

async function draw(serverUrl: string, photos: readonly FamilyPhoto[]): Promise<GuestCharacter | null> {
  const base = `${trimTrailingSlashes(serverUrl)}/api/jellyfin`;
  const worn = await Promise.all(
    photos.filter((photo) => photo.imageTag).map((photo) => weigh(`${accountPhotoPath(base, photo.userId)}?tag=${encodeURIComponent(photo.imageTag ?? "")}&${WORN_PHOTO_QUERY}`)),
  );
  const id = await drawGuestCharacter(shuffledTroupe(Math.random), new Set(worn.filter((weight) => weight !== null)), (candidate) => weigh(avatarImageUrl(serverUrl, candidate, "full")));
  const uri = id ? avatarImageUrl(serverUrl, id, "full") : null;
  if (!id || !uri) return null;
  // Dans la réserve d'images avant que la page ne s'ouvre : il y est déjà quand elle paraît.
  await Image.prefetch(uri).catch(() => undefined);
  return { id, uri };
}

/**
 * Le personnage proposé à un NOUVEL INVITÉ (tv-core `guestCharacter`) : un tirage
 * par ouverture de la page, fait d'avance pendant qu'on lit la liste (`open` :
 * la page est là, il ne bouge plus). `undefined` : le serveur n'habille pas les
 * invités (`useGuestPhotoCapable`), la page montre l'initiale ; `null` : il se
 * tire encore.
 *
 * `dress` le pose sur l'invité qui vient de naître, par le même envoi que
 * « Changer la photo ». Un échec se tait : l'invité est là, avec son initiale,
 * et sa fiche permet de choisir. Rendu au bout de `DRESS_HOLD_MS` au plus,
 * l'envoi continuant derrière.
 */
export function useGuestCharacter({ ready, open, photos }: { ready: boolean; open: boolean; photos: readonly FamilyPhoto[] }) {
  const { storage } = useTentacleConfig();
  const queryClient = useQueryClient();
  const capable = useGuestPhotoCapable();
  const serverUrl = storage.getItem("tentacle_server_url");
  const [drawn, setDrawn] = useState<GuestCharacter | null>(null);
  const family = useRef(photos);
  family.current = photos;
  const round = useRef(0);
  const worn = photos.map((photo) => photo.imageTag ?? "").join("|");
  useEffect(() => {
    if (!capable || !ready || open || !serverUrl) return;
    const mine = ++round.current;
    // Celui d'avant est peut-être porté, maintenant.
    setDrawn(null);
    void draw(serverUrl, family.current).then((next) => {
      if (round.current === mine) setDrawn(next);
    });
  }, [capable, ready, open, serverUrl, worn]);

  const dress = useCallback(async (userId: string, id: string): Promise<void> => {
    const sent = sendGuestPhoto(serverUrl, userId, id).then(
      () => {
        void queryClient.invalidateQueries({ queryKey: TV_FAMILY_LISTING_KEY });
        // Attendue : la liste relue paraît avec la photo.
        return queryClient.invalidateQueries({ queryKey: FAMILY_KEY });
      },
      () => undefined,
    );
    await withTimeout(sent, DRESS_HOLD_MS).catch(() => undefined);
  }, [queryClient, serverUrl]);

  return { character: capable ? drawn : undefined, dress };
}
