import { useEffect, useRef, useState } from "react";
import { TentacleCast, type CastStateEvent } from "../../../modules/tentacle-cast";
import type { PlayerSession } from "../session/playerSession";

export interface Cast {
  /** Une télé est à portée, ou reliée : le bouton se montre. */
  available: boolean;
  /** Une télé a la main : l'écran devient sa télécommande. */
  active: boolean;
  connecting: boolean;
  deviceName: string | null;
  /** La liste des télés du système ; reliée, sa fenêtre pour arrêter. */
  pick: () => void;
  stop: () => void;
}

const AWAY: CastStateEvent = { state: "unavailable", deviceName: null };

/**
 * Google Cast (Android) : l'app dit au moteur qu'une télé prend la main ou la rend ; lui négocie un flux pour elle, à la même
 * place, avec les mêmes pistes. Le reste passe par le lecteur en place (`CastSurface`). Quitter le lecteur arrête la diffusion.
 */
export function useCast(session: PlayerSession): Cast {
  const [tv, setTv] = useState<CastStateEvent>(AWAY);
  useEffect(() => {
    let left = false;
    const listening = TentacleCast.addListener("onCastState", setTv);
    void TentacleCast.start().then(async (started) => {
      const now = started ? await TentacleCast.getState() : null;
      if (now && !left) setTv(now);
    });
    return () => { left = true; listening?.remove(); };
  }, []);

  const connected = tv.state === "connected";
  const told = useRef(false);
  useEffect(() => {
    if (told.current === connected) return;
    told.current = connected;
    session.gesture({ kind: "cast", active: connected });
  }, [connected, session]);

  const connecting = tv.state === "connecting";
  return {
    available: connected || connecting || tv.state === "notConnected",
    active: connected || connecting,
    connecting,
    deviceName: tv.deviceName,
    pick: TentacleCast.showPicker,
    stop: TentacleCast.endSession,
  };
}
