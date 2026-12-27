import { useEffect, useState } from "react";
import { askCore, readyCoreDoor } from "@tentacle-tv/api-client";
import { getDisplayModes, setPreferredDisplayMode } from "../../../modules/mpv-player";
import { useEngineSettings } from "./engineSettings";

/**
 * Android : l'écran calé sur la cadence du film, le temps de la lecture (le moteur choisit le mode, `screenMode`). Rend la
 * fréquence prise ; 0 : l'écran garde la sienne — réglage éteint, écran inconnu, ou iOS, qui s'en charge seul.
 */
export function useFilmRefreshRate(frameRate: number | null): number {
  const { matchFrameRate } = useEngineSettings();
  const [mode, setMode] = useState<{ id: number; refreshRate: number } | null>(null);

  useEffect(() => {
    const screen = matchFrameRate ? getDisplayModes() : null;
    const door = readyCoreDoor();
    if (!screen || !door) {
      setMode(null);
      return;
    }
    let left = false;
    void askCore(door, {
      domain: "playback", type: "screenMode", modes: screen.modes, current: screen.currentModeId ?? null, frameRate,
    }).then((reply) => { if (!left) setMode(reply.ok ? reply.data : null); });
    return () => { left = true; };
  }, [matchFrameRate, frameRate]);

  const id = mode?.id ?? 0;
  useEffect(() => {
    if (id === 0) return;
    setPreferredDisplayMode(id);
    return () => setPreferredDisplayMode(0);
  }, [id]);
  return mode?.refreshRate ?? 0;
}
