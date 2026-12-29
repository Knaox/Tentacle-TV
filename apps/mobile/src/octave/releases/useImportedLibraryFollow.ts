/**
 * Octave mobile — une sortie importée EN ROUTE vers la bibliothèque Jellyfin (`onTheWay`, posé par le moteur) : sa page se relit
 * tant qu'elle est ouverte et l'app devant. ENTRÉE, le moteur donne l'album de la bibliothèque (`libraryAlbumId`), et la page
 * lui cède la place comme à tout album qu'elle a déjà.
 */

import { useEffect } from "react";
import { AppState } from "react-native";
import type { MusicAlbum } from "@tentacle-tv/shared/music";

const REREAD_MS = 20_000;

export function useImportedLibraryFollow(album: MusicAlbum | null | undefined, reread: () => unknown): void {
  const onTheWay = (album as { onTheWay?: boolean } | null | undefined)?.onTheWay === true;
  useEffect(() => {
    if (!onTheWay) return;
    const timer = setInterval(() => {
      if (AppState.currentState === "active") void reread();
    }, REREAD_MS);
    return () => clearInterval(timer);
  }, [onTheWay, reread]);
}
