import { useEffect, useRef } from "react";
import type { PlayerParts } from "./usePlayer";

/**
 * Développement : le lecteur se lit et se pilote depuis l'inspecteur (`globalThis.__tentaclePlayer`). Les bancs s'en servent ;
 * une app livrée n'en a rien. L'adresse du flux n'en sort pas : elle porte le jeton.
 */
export function useDevHandle(player: PlayerParts): void {
  const latest = useRef(player);
  latest.current = player;
  useEffect(() => {
    if (!__DEV__) return;
    const host = globalThis as { __tentaclePlayer?: unknown };
    const own = {
      read: () => {
        const { view, session, finished } = latest.current;
        const { load, item, ...rest } = view;
        return {
          ...rest, clock: session.clock.read(), finished: finished?.itemId ?? null, itemId: item?.itemId ?? null, title: item?.title ?? null,
          load: load ? { load: load.load, engine: load.engine, kind: load.kind, startSeconds: load.startSeconds, offsetSeconds: load.offsetSeconds, bitrate: load.bitrate } : null,
          audioTracks: item?.audioTracks.map(({ index, line }) => ({ index, line })) ?? [],
          subtitleTracks: item?.subtitleTracks.map(({ index, line }) => ({ index, line })) ?? [],
        };
      },
      gesture: (...args: Parameters<PlayerParts["session"]["gesture"]>) => latest.current.session.gesture(...args),
      pause: (paused: boolean) => latest.current.session.askPaused(paused),
      seekTo: (seconds: number) => latest.current.session.seekTo(seconds),
      seekBy: (delta: number) => latest.current.session.seekBy(delta),
      go: (itemId: string) => latest.current.go(itemId),
      leave: () => latest.current.leave(),
      system: (step: string) => latest.current.session.currentSurface()?.debugSystem?.(step) ?? null,
      smallWindow: () => latest.current.pip.enter(),
    };
    host.__tentaclePlayer = own;
    return () => { if (host.__tentaclePlayer === own) delete host.__tentaclePlayer; };
  }, []);
}
