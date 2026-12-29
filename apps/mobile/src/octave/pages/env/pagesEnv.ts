/**
 * Octave mobile — ce que les pages tiennent de l'APPLICATION : l'extension de
 * musique de ce serveur (ou rien), dite par le moteur ; le stockage de l'appareil (préchargé,
 * synchrone : `RNStorageAdapter`), le propriétaire de la mémoire (serveur +
 * compte, un profil de la Famille compris) et l'adresse affichable d'une
 * pochette (`artworkAccess.ts`, `../ui/artworkSource.ts`).
 */

import { useCallback, useMemo } from "react";
import { useTentacleConfig, type MusicProvider } from "@tentacle-tv/api-client";
import type { OctaveDeviceStore } from "@tentacle-tv/shared/octave";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { useMobileMusicProvider } from "../../audio/useMobileMusicProvider";
import { artworkOfUrl, signedUri } from "../ui/artworkSource";
import { useArtworkAccess } from "./artworkAccess";
import "./engineRows";
import { octaveOwnerOf } from "./owner";

export { octaveOwnerOf };

/** L'extension de musique de ce serveur pour ce compte, ou `null` : la porte du lecteur mobile (une seule). */
export function useOctavePagesProvider(): MusicProvider | null {
  return useMobileMusicProvider();
}

/** Le stockage synchrone de l'appareil, vu par les règles des pages. */
export function useDeviceStore(): OctaveDeviceStore {
  return useTentacleConfig().storage;
}

export function useOctaveOwner(): string | null {
  const store = useDeviceStore();
  const { serverUrl } = useServerUrl();
  const rawUser = store.getItem("tentacle_user");
  return useMemo(() => octaveOwnerOf(serverUrl, rawUser), [serverUrl, rawUser]);
}

export type ArtworkResolver = (url: string | null | undefined) => string | null;

/** L'adresse d'une image hors d'une pochette dessinée (les couleurs d'une page, un fond) : entière, signée si elle est à nous. */
export function useArtworkResolver(): ArtworkResolver {
  const access = useArtworkAccess();
  return useCallback(
    (url) => {
      const art = artworkOfUrl(url, access);
      return art && signedUri(art.uri, art.ours, access);
    },
    [access],
  );
}
