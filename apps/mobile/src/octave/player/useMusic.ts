/** La musique, lue par un composant : il ne se redessine que si SA tranche change. */
import { useSyncExternalStore } from "react";
import { musicPosition, musicView, type MusicPosition, type MusicView } from "./music";

export function useMusic<T>(select: (view: MusicView) => T): T {
  const read = () => select(musicView.get());
  return useSyncExternalStore(musicView.subscribe, read, read);
}

/** Un titre est là (en lecture ou en pause). */
export const useMusicHere = (): boolean => useMusic((view) => view.snapshot.current !== null);
export const useMusicKey = (): string | null => useMusic((view) => view.snapshot.current?.key ?? null);

const never = () => () => undefined;

/** La position, réduite à ce qui se dessine : le composant ne se redessine que si `read` rend autre chose. */
export function useMusicPosition<T>(shown: boolean, read: (position: MusicPosition) => T): T {
  const get = () => read(musicPosition.get());
  return useSyncExternalStore(shown ? musicPosition.subscribe : never, get, get);
}

/** Où en est le titre à cet instant : la dernière position dite, glissée du temps écoulé si le son avance. */
export function positionNow({ positionMs, durationMs, running, at }: MusicPosition): number {
  const now = running ? positionMs + Date.now() - at : positionMs;
  return durationMs === null ? now : Math.min(now, durationMs);
}
