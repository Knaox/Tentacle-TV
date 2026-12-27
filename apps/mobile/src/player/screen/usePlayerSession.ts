import { useCallback, useEffect, useLayoutEffect, useState, useSyncExternalStore } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { askCore } from "@tentacle-tv/api-client";
import type { PlayerExit } from "@tentacle-tv/core/generated/PlayerExit";
import { engineTarget, registerOpenPlayer, type PlayTarget } from "../openPlayer";
import { refreshAfterWatching } from "../session/oldCaches";
import { playerDoor } from "../session/playerDoor";
import { playerSetup } from "../session/playerSetup";
import { PlayerSession } from "../session/playerSession";
import type { SessionView } from "../session/sessionView";

export interface PlayerScreenSession {
  session: PlayerSession;
  view: SessionView;
  /** On quitte : la séance se ferme, l'image reste jusqu'à ce que la page soit partie ; le lecteur s'éteint avec elle. */
  fold: () => void;
}

/**
 * La séance de cet écran. Il n'y en a qu'une, du premier titre au dernier : passer d'un épisode à l'autre ferme l'un et ouvre
 * l'autre sans quitter l'écran.
 */
export function usePlayerSession(leave: { current: (to: PlayerExit) => void }): PlayerScreenSession {
  const [session] = useState(() => new PlayerSession({
    door: playerDoor,
    ask: askCore,
    leave: (to) => leave.current(to),
  }));
  const view = useSyncExternalStore(session.subscribe, session.read);
  const caches = useQueryClient();
  /** Ferme la séance, une fois ; ce que l'app montre du titre se relit. */
  const finish = useCallback((close: () => Promise<unknown>) => {
    const { started, closing } = session.read();
    const told = close();
    if (started && !closing) refreshAfterWatching(caches, told);
  }, [session, caches]);
  const fold = useCallback(() => finish(() => session.fold()), [finish, session]);
  // La page est partie. Avant ses enfants : le lecteur est encore là pour s'éteindre — moteur, petite fenêtre, écran verrouillé.
  useLayoutEffect(() => () => session.currentSurface()?.release(), [session]);
  useEffect(() => {
    // Demandé d'ailleurs (un autre lecteur, la musique) : tout s'éteint MAINTENANT.
    const unregister = registerOpenPlayer(() => {
      session.currentSurface()?.release();
      finish(() => session.end());
    });
    return () => {
      unregister();
      finish(() => session.end());
    };
  }, [session, finish]);
  return { session, view, fold };
}

/**
 * Ouvre le titre de cet écran, et le suivant quand il change. Dans une salle qui le joue déjà, le moteur l'ouvre où elle en
 * est. Rend de quoi le rouvrir : « Revoir », « Réessayer ».
 */
export function useOpening(session: PlayerSession, target: PlayTarget): (startSeconds: number | null) => void {
  const { itemId, version, fromServer } = target;
  // Rouvrir le même titre est une demande de plus, pas une adresse de plus.
  const [again, setAgain] = useState<{ itemId: string; startSeconds: number | null; count: number } | null>(null);
  const mine = again?.itemId === itemId ? again : null;
  const startSeconds = mine ? mine.startSeconds : target.startSeconds;
  const count = mine?.count ?? 0;
  useEffect(() => {
    void session.open(engineTarget({ itemId, version, startSeconds, fromServer }), playerSetup());
  }, [session, itemId, version, startSeconds, fromServer, count]);
  return useCallback((from: number | null) => {
    setAgain((before) => ({ itemId, startSeconds: from, count: (before?.count ?? 0) + 1 }));
  }, [itemId]);
}
