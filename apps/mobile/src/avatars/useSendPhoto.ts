/**
 * Une photo part : celle du compte chez Jellyfin (`avatarUpload`), celle d'un invité par le serveur (`familyGuestPhoto`).
 * Une à la fois. Ceux qui la montrent se relisent d'eux-mêmes ; la copie de l'appareil suit.
 */
import { useCallback, useRef, useState } from "react";
import { useCoreGesture } from "@tentacle-tv/api-client";
import { useAppStorage } from "@/providers/AppStorageContext";
import { refreshStoredUser } from "@/auth/refreshStoredUser";
import { syncAvatarCache } from "@/offline/avatarCache";
import { getAppSession } from "@/session/appSession";
import type { PhotoPayload } from "./photoChain";
import type { PhotoTarget } from "./photoTarget";

/** Le code d'un refus ; `null` : la photo est en place. */
export type PhotoRefusal = string | null;

const UNREADABLE = "photo_unreadable";
export const PHOTO_BUSY = "photo_busy";

export function useSendPhoto(target: PhotoTarget) {
  const storage = useAppStorage();
  const [sending, setSending] = useState(false);
  const flying = useRef(false);
  const account = useCoreGesture({ ask: ({ base64, mime }: PhotoPayload) => ({ domain: "accounts", type: "avatarUpload", image: base64, contentType: mime }) });
  const guest = useCoreGesture({
    ask: ({ userId, photo }: { userId: string; photo: PhotoPayload }) => ({ domain: "family", type: "familyGuestPhoto", userId, image: photo.base64, contentType: photo.mime }),
  });
  const { run: sendAccount } = account;
  const { run: sendGuest } = guest;

  const send = useCallback(async (read: () => Promise<PhotoPayload>): Promise<PhotoRefusal> => {
    if (flying.current) return PHOTO_BUSY;
    flying.current = true;
    setSending(true);
    try {
      const photo = await read();
      if (target.kind === "guest") {
        const sent = await sendGuest({ userId: target.userId, photo });
        return sent.ok ? null : sent.code;
      }
      const sent = await sendAccount(photo);
      if (!sent.ok) return sent.code;
      // Le compte gardé prend sa nouvelle étiquette : c'est elle qui change l'image partout.
      await refreshStoredUser();
      const { userId, serverUrl, token } = getAppSession();
      if (userId && serverUrl && token) syncAvatarCache(userId, serverUrl, token, storage);
      return null;
    } catch {
      return UNREADABLE;
    } finally {
      flying.current = false;
      setSending(false);
    }
  }, [target, sendAccount, sendGuest, storage]);
  return { send, sending };
}
