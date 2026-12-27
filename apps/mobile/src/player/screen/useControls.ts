import { useCallback, useEffect, useRef, useState } from "react";
import type { PlayerSession } from "../session/playerSession";

/** Sans un geste, les commandes se retirent. */
const HIDE_AFTER_MS = 4000;

export interface Controls {
  shown: boolean;
  /** Un geste : elles paraissent, ou restent. */
  wake: () => void;
  toggle: () => void;
  hide: () => void;
}

/**
 * Les commandes à l'écran, ou non. `pinned` : elles restent (en pause, un panneau ouvert, un doigt sur la barre, une télé).
 * Le moteur le sait : il tient ses décomptes et replace le bouton de saut.
 */
export function useControls(session: PlayerSession, itemId: string | null, pinned: boolean): Controls {
  const [shown, setShown] = useState(true);
  const [touches, setTouches] = useState(0);
  useEffect(() => {
    if (!shown || pinned) return;
    const timer = setTimeout(() => setShown(false), HIDE_AFTER_MS);
    return () => clearTimeout(timer);
  }, [shown, pinned, touches]);
  // Chaque titre est une séance neuve pour le moteur : il le réapprend.
  useEffect(() => { if (itemId) session.gesture({ kind: "controls", visible: shown }); }, [session, shown, itemId]);

  const latest = useRef(shown);
  latest.current = shown;
  const wake = useCallback(() => { setShown(true); setTouches((n) => n + 1); }, []);
  const hide = useCallback(() => setShown(false), []);
  const toggle = useCallback(() => (latest.current ? hide() : wake()), [hide, wake]);
  return { shown, wake, toggle, hide };
}
