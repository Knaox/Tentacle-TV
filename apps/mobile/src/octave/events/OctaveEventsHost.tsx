/**
 * Octave mobile — la musique EN DIRECT, UNE souscription par coquille :
 * les évènements `music:*` du canal des comptes (`/api/ws`, jeton de la session : en profil de la Famille, le
 * socket est celui du profil). Chacun relit ce qu'il rend faux et rien d'autre (`applyOctaveEvent` : listes,
 * cœurs, playlists, tri d'une liste — la file et le titre en cours sont au moteur, qui les suit lui-même), et réveille la tenue à jour du hors ligne (`signalMusicEvent`,
 * m5). Une playlist ou un like changé au bureau se voit ici, et inversement — jamais un relevé. Au retour du
 * socket après une coupure, toute la musique se relit une fois. Ne rend rien.
 */

import { useCallback, useEffect } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { applyOctaveEvent, setClientFetchAnnounced, useMusicCapability, useMusicEvents, useServerCapability, useTentacleConfig } from "@tentacle-tv/api-client";
import { signalMusicEvent } from "@tentacle-tv/offline-core/music";
import type { MusicEvent } from "@tentacle-tv/shared/music";

export function OctaveEventsHost() {
  const qc = useQueryClient();
  const capable = useMusicCapability();
  const { storage } = useTentacleConfig();
  const token = storage.getItem("tentacle_token");
  const onEvent = useCallback(
    (event: MusicEvent) => {
      applyOctaveEvent(qc, null, event);
      signalMusicEvent(event);
    },
    [qc],
  );
  useMusicEvents({ enabled: capable && !!token, token, onEvent });
  // Les requêtes que l'extension confie à CE téléphone, c'est le moteur qui les exécute ; les recherches et les vues d'ici
  // se disent encore capables d'en recevoir la réponse.
  const delegates = useServerCapability("plugins.clientFetch") && capable && !!token;
  useEffect(() => {
    setClientFetchAnnounced(delegates);
    return () => setClientFetchAnnounced(false);
  }, [delegates]);
  return null;
}
