import { useCallback, useEffect, useMemo, useRef, useSyncExternalStore } from "react";
import {
  useGroupIntroSkip, useGroupSkipCountdown, useGroupSyncEngine, useIntroSkipRefusal, useWatchTogetherOrIdle,
} from "@tentacle-tv/api-client";
import { isBarrierParticipant } from "@tentacle-tv/shared";
import type { PlaybackOverlayEffect } from "@tentacle-tv/core/generated/PlaybackOverlayEffect";
import { installBenchProbe, benchRaw } from "@/watchTogether/player/benchProbe";
import { useMobileWtTransport } from "@/watchTogether/player/useMobileWtTransport";
import type { FilmClock } from "../session/clock";
import type { PlayerSession } from "../session/playerSession";
import type { SessionView } from "../session/sessionView";
import type { RoomStart } from "./useRoomStart";

export interface Room {
  active: boolean;
  setPaused: (paused: boolean) => void;
  seekTo: (seconds: number) => void;
  seekBy: (delta: number) => void;
}

/** La position du film, à la seconde : la salle la compare à la sienne. */
function useSecond(clock: FilmClock, watched: boolean): number {
  const follow = useCallback((changed: () => void) => (watched ? clock.follow(changed) : () => undefined), [clock, watched]);
  return useSyncExternalStore(follow, () => (watched ? Math.floor(clock.read().position) : 0));
}

/**
 * Le lecteur dans une SALLE de « Regarder ensemble ». Trois fils : la synchronisation commune tient le lecteur par son port
 * (pause, saut, vitesse) ; les gestes d'ici lui sont annoncés ; ce qu'elle retient — un passage à sauter, la suite — est dit
 * au moteur, qui rend en retour ce que la salle doit entendre. Hors salle, tout passe tel quel.
 */
export function useRoom({ itemId, start, session, view, hearEffects }: {
  itemId: string;
  start: RoomStart;
  session: PlayerSession;
  view: SessionView;
  /** Pose qui écoute les effets du moteur (`PlayerSessionNews.room`). */
  hearEffects: { current: (effect: PlaybackOverlayEffect) => void };
}): Room {
  const { clock } = session;
  const { room, selfId } = useWatchTogetherOrIdle();
  const sync = useRef<ReturnType<typeof useGroupSyncEngine> | null>(null);
  const failed = view.state?.problem != null || view.dead;

  const transport = useMobileWtTransport({
    active: start.active,
    barrier: isBarrierParticipant(room, selfId),
    commands: { setPaused: (paused) => session.setPaused(paused), seek: (seconds) => session.seekTo(seconds), cancelAutoNext: () =>
      session.gesture({ kind: "overlay", gesture: { kind: "remoteNextDismiss" } }) },
    paused: view.paused, buffering: view.buffering, videoReady: view.ready,
    // L'horloge de la séance est déjà celle du film.
    streamOffset: 0,
    signals: {
      notifyBuffering: (buffering) => sync.current?.notifyBuffering(buffering),
      notifyPlayState: (paused, options) => sync.current?.notifyPlayState(paused, options),
    },
  });
  const engine = useGroupSyncEngine({ itemId, transportRef: transport.transportRef, claimStartSeconds: start.claimSeconds });
  sync.current = engine;
  const { active } = engine;

  // Chaque position du lecteur, à l'instant où il la dit, et chaque saut posé.
  const { wrapProgress, onSeekComplete, rate } = transport;
  useEffect(() => {
    const hear = wrapProgress(() => undefined);
    return clock.follow(({ position }) => hear({ currentTime: position, playableDuration: 0 }));
  }, [clock, wrapProgress]);
  useEffect(() => session.onLanded(onSeekComplete), [session, onSeekComplete]);
  useEffect(() => session.setRate(rate), [session, rate]);

  // Un flux qui se refait (qualité, piste) : la salle attend ce lecteur, à la place où il va.
  const load = view.load?.load ?? 0;
  useEffect(() => {
    if (load > 1 && active) sync.current?.notifyBuffering(true, clock.read().position);
  }, [load]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => { if (failed && active) sync.current?.notifyFatalError(); }, [failed, active]);

  // Les passages : la salle retient ou arme, le moteur montre ; un refus voyage dans les deux sens.
  const { groupSkip, onSkipPropose, skipHeld } = useGroupSkipCountdown(itemId, useSecond(clock, active));
  const held = !engine.onGroupItem || skipHeld;
  const skipOf = groupSkip?.segmentType ?? null;
  const skipIn = groupSkip?.countdownSeconds ?? 0;
  useEffect(() => {
    if (!active) return;
    session.gesture({ kind: "room", room: { held, skip: skipOf ? { segmentType: skipOf, countdownSeconds: skipIn } : null } });
  }, [active, held, skipOf, skipIn, session, load]);
  useEffect(() => { if (active) return () => session.gesture({ kind: "room", room: null }); }, [active, session]);
  useGroupIntroSkip(engine.notifySkipIntroDismiss);
  const refusal = useIntroSkipRefusal();
  const refusals = useRef(refusal.counter);
  useEffect(() => {
    if (refusals.current === refusal.counter) return;
    refusals.current = refusal.counter;
    session.gesture({ kind: "overlay", gesture: { kind: "remoteSegmentDismiss", segmentType: refusal.type } });
  }, [refusal, session]);
  hearEffects.current = (effect) => {
    if (!active) return;
    if (effect.kind === "skipPropose") onSkipPropose(effect);
    else if (effect.kind === "segmentDismissNotify") engine.notifySkipIntroDismiss(effect.segmentType);
    else if (effect.kind === "nextDismissNotify") engine.notifyAutoNextDismiss();
  };

  // Les gestes d'ici : reprendre se DEMANDE à la salle, qui repart d'un seul pas ; un saut s'annonce.
  const setPaused = useCallback((paused: boolean) => {
    if (!paused && sync.current?.active && sync.current.requestPlay()) return;
    session.setPaused(paused);
  }, [session]);
  const seekTo = useCallback((seconds: number) => {
    session.seekTo(seconds);
    if (sync.current?.active) sync.current.notifySeek(seconds, { explicit: true });
  }, [session]);
  const seekBy = useCallback((delta: number) => {
    if (!sync.current?.active) return session.seekBy(delta);
    const { position, duration } = clock.read();
    const from = session.read().state?.seekTarget ?? position;
    seekTo(Math.max(0, duration > 0 ? Math.min(from + delta, duration) : from + delta));
  }, [session, clock, seekTo]);

  useBench({ itemId, session, setPaused, seekBy, at: () => transport.transportRef.current?.getPositionSeconds() ?? null, rate });
  return useMemo(() => ({ active, setPaused, seekTo, seekBy }), [active, setPaused, seekTo, seekBy]);
}

/** Développement : le banc à deux appareils lit la position et joue les gestes d'ici. Rien dans une app livrée. */
function useBench(probe: { itemId: string; session: PlayerSession; setPaused: (paused: boolean) => void; seekBy: (delta: number) => void; at: () => number | null; rate: number }): void {
  const latest = useRef(probe);
  latest.current = probe;
  useEffect(() => installBenchProbe({
    sample: () => {
      const { itemId, session, at, rate } = latest.current;
      const { paused, ready } = session.read();
      return { pos: at(), raw: { ...benchRaw }, paused, rate, ready, route: `/watch/${itemId}` };
    },
    action: (kind, value) => {
      if (kind === "seekBy") latest.current.seekBy(value ?? 0);
      else latest.current.setPaused(kind === "pause");
    },
  }), []);
}
