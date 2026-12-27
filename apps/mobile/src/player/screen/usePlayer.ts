import { useCallback, useMemo, useRef, useState } from "react";
import { useRouter, type Href } from "expo-router";
import { useQueryClient } from "@tanstack/react-query";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import type { PlayerExit } from "@tentacle-tv/core/generated/PlayerExit";
import type { ProblemActionKey } from "@tentacle-tv/core/generated/ProblemActionKey";
import type { ProblemModel } from "@tentacle-tv/core/generated/ProblemModel";
import { setManualOffline } from "@/offline/connectivityStore";
import { usePlayerRemote } from "@/session/usePlayerRemote";
import type { PlayTarget } from "../openPlayer";
import { useAirPlay } from "../outputs/useAirPlay";
import { useAway } from "../outputs/useAway";
import { useCast, type Cast } from "../outputs/useCast";
import { usePip, type Pip } from "../outputs/usePip";
import { useBenchProbe } from "@/watchTogether/player/useBenchProbe";
import { refreshAfterWatching } from "../session/oldCaches";
import type { PlayerSession } from "../session/playerSession";
import type { SessionView } from "../session/sessionView";
import { FILE_GONE, isSessionAction, NO_ENGINE } from "./playerExits";
import { useOpening, usePlayerSession } from "./usePlayerSession";

export interface PlayerParts {
  session: PlayerSession;
  view: SessionView;
  cast: Cast;
  pip: Pip;
  airPlay: ReturnType<typeof useAirPlay>;
  /** La taille de l'image, une fois connue. */
  picture: { width: number; height: number } | null;
  setPicture: (width: number, height: number) => void;
  /** L'échec à montrer, en mots et en gestes. */
  problem: ProblemModel | null;
  act: (key: ProblemActionKey) => void;
  /** Le film est fini, rien ne l'enchaîne : ce qu'on vient de voir. La séance, elle, est fermée. */
  finished: PlaybackWatchItem | null;
  next?: () => void;
  previous?: () => void;
  go: (itemId: string) => void;
  again: () => void;
  leave: () => void;
}

/** Tout ce que l'écran du lecteur assemble : la séance, les sorties de l'image, la télécommande, les chemins. */
export function usePlayer(target: PlayTarget, back: () => void, straighten: () => Promise<void>): PlayerParts {
  const { itemId } = target;
  const router = useRouter();
  const caches = useQueryClient();
  const exits = useRef<(to: PlayerExit) => void>(() => undefined);
  const { session, view, fold } = usePlayerSession(exits);
  const { item, state } = view;
  const [finished, setFinished] = useState<PlaybackWatchItem | null>(null);

  // Un autre épisode : le même écran, une autre adresse. La séance suit (`useOpening`).
  const go = useCallback((to: string) => {
    setFinished(null);
    router.setParams({ itemId: to, version: undefined, start: undefined, source: undefined });
  }, [router]);
  const goTo = useCallback((neighbour: "previousEpisode" | "nextEpisode") => {
    const to = session.read().item?.[neighbour]?.itemId;
    if (to) go(to);
  }, [session, go]);
  const { next, previous } = useMemo(() => ({ next: () => goTo("nextEpisode"), previous: () => goTo("previousEpisode") }), [goTo]);
  const setPaused = useCallback((paused: boolean) => session.askPaused(paused), [session]);
  const seekBy = useCallback((delta: number) => session.seekBy(delta), [session]);
  const reopen = useOpening(session, target);
  useBenchProbe(itemId, session);

  /** On ne part qu'une fois, d'un écran debout : ce que la page découvre l'est aussi. */
  const gone = useRef(false);
  const part = useCallback((to: () => void) => {
    if (gone.current) return;
    gone.current = true;
    fold();
    void straighten().then(to);
  }, [fold, straighten]);
  const leave = useCallback(() => part(back), [part, back]);
  const replace = useCallback((href: Href) => part(() => router.replace(href)), [part, router]);
  const again = useCallback(() => { setFinished(null); reopen(0); }, [reopen]);

  const problem = state?.problem ?? (state?.missingFile ? FILE_GONE : view.dead ? NO_ENGINE : null);
  const airPlay = useAirPlay(session);
  const cast = useCast(session);
  const [picture, setPictureSize] = useState<{ width: number; height: number } | null>(null);
  const setPicture = useCallback((width: number, height: number) => setPictureSize({ width, height }), []);
  const pip = usePip({
    paused: view.paused, started: view.started, ended: view.ended || finished !== null, failed: problem !== null, remote: airPlay.active || cast.active,
    picture, setPaused, seekBy, enterOwn: () => session.currentSurface()?.enterPictureInPicture(), onClosed: leave,
  });
  useAway(session, pip.active || cast.active);

  exits.current = (to) => {
    switch (to.kind) {
      case "episode": return go(to.itemId);
      case "page": return replace(`/media/${to.itemId}`);
      case "next": return next();
      case "end": {
        // Le film est vu : la séance le dit à Jellyfin maintenant, pas quand on quittera la page.
        setFinished(session.read().item);
        session.currentSurface()?.release();
        refreshAfterWatching(caches, session.close());
      }
    }
  };

  const act = useCallback((key: ProblemActionKey) => {
    const { dead, state: now } = session.read();
    // Le fichier n'est plus là : rouvrir le cherche encore, puis passe par le serveur s'il répond.
    if ((dead || now?.missingFile) && key === "retry") return reopen(target.startSeconds ?? null);
    if (isSessionAction(key)) return session.gesture({ kind: "problem", key });
    switch (key) {
      case "signIn": return replace("/(auth)/login");
      case "offlineLibrary": return replace("/on-device");
      // Le fichier gardé ne se lit pas : le même titre, par le serveur, à la même place.
      case "playOnline": return router.setParams({ source: "server" });
      case "goOnline":
        setManualOffline(false);
        return reopen(target.startSeconds ?? null);
      default: return leave();
    }
  }, [session, reopen, target.startSeconds, router, replace, leave]);

  usePlayerRemote({
    stop: leave, next, previous,
    pause: () => setPaused(true), play: () => setPaused(false), isPaused: () => session.read().paused,
    seekTo: (seconds) => session.seekTo(seconds), positionSeconds: () => session.clock.read().position,
    audio: (index) => session.gesture({ kind: "audio", index }),
    subtitle: (index) => session.gesture({ kind: "subtitle", index }),
  });

  return {
    session, view, cast, pip, airPlay, picture, setPicture, problem, act, finished, go, again, leave,
    next: item?.nextEpisode ? next : undefined, previous: item?.previousEpisode ? previous : undefined,
  };
}
