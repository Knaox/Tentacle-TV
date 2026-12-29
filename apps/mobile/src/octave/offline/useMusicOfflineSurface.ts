/**
 * Octave (mobile) — ce que l'interface propose de la musique gardée : le moteur rassemble ce que le serveur sait faire, le droit
 * du compte de l'appareil (jamais d'un profil), ceux de l'extension et ce qui est déjà gardé. Sans réseau, ce qu'il en sait.
 */
import { useEffect, useRef, useSyncExternalStore } from "react";
import type { MusicOfflineSurface } from "@tentacle-tv/core/generated/octave/MusicOfflineSurface";
import { useKept } from "./askKept";
import { keepsSomeMusic, subscribeKeptMusic } from "./keptMusic";
import { NO_MUSIC_OFFLINE } from "./musicOfflineContext";

export function useMusicOfflineSurface(): MusicOfflineSurface {
  const { data, reload } = useKept<"surface">({ what: "surface" });
  // Le premier titre gardé, le dernier retiré : sans le droit d'en garder d'autres, tout se montre ou s'efface avec lui.
  const some = useSyncExternalStore(subscribeKeptMusic, keepsSomeMusic, keepsSomeMusic);
  const had = useRef(some);
  useEffect(() => {
    if (had.current === some) return;
    had.current = some;
    void reload();
  }, [some, reload]);
  return data ?? NO_MUSIC_OFFLINE;
}
