import { useCallback, useEffect, useRef, useState } from "react";
import { Image } from "expo-image";
import { askCore, readyCoreDoor } from "@tentacle-tv/api-client";
import type { PlaybackTrickplayFrame } from "@tentacle-tv/core/generated/PlaybackTrickplayFrame";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import { LatestOnly } from "./frameAsker";

/** Le temps de film que porte une planche, en secondes : au-delà, l'image vient d'une autre. */
function spanOf(frame: PlaybackTrickplayFrame, everyMs: number): number {
  const across = Math.max(1, Math.round(frame.sheetWidth / frame.width));
  const down = Math.max(1, Math.round(frame.sheetHeight / frame.height));
  return (across * down * everyMs) / 1000;
}

/**
 * La vignette du film à un instant : le moteur dit la planche et la case. `null` : ce titre n'en a pas, ou pas encore. Les
 * planches voisines se chargent d'avance : passer de l'une à l'autre ne clignote pas.
 */
export function useFrame(item: PlaybackWatchItem | null): { frame: PlaybackTrickplayFrame | null; look: (seconds: number) => void } {
  const [frame, setFrame] = useState<PlaybackTrickplayFrame | null>(null);
  const asker = useRef<LatestOnly<number> | null>(null);
  const itemId = item?.itemId;
  const selection = item?.trickplay ?? null;
  useEffect(() => {
    setFrame(null);
    if (!itemId || !selection) return;
    const seen = new Set<string>();
    const ask = async (seconds: number) => {
      const door = readyCoreDoor();
      if (!door || seconds < 0) return null;
      const reply = await askCore(door, { domain: "playback", type: "trickplayFrame", itemId, selection, positionMs: seconds * 1000 });
      return reply.ok ? reply.data : null;
    };
    const own = new LatestOnly<number>(async (seconds) => {
      const found = await ask(seconds);
      if (!found || asker.current !== own) return;
      setFrame(found);
      if (seen.has(found.url)) return;
      seen.add(found.url);
      const span = spanOf(found, selection.info.Interval);
      for (const near of [seconds + span, seconds - span]) void ask(near).then((next) => { if (next && next.url !== found.url) void Image.prefetch(next.url); });
    });
    asker.current = own;
    return () => { own.stop(); asker.current = null; };
  }, [itemId, selection]);
  const look = useCallback((seconds: number) => asker.current?.want(seconds), []);
  return { frame, look };
}
