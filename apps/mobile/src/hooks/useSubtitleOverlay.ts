/** La réplique d'une bande-annonce à cet instant : le fichier se lit ici, le moteur en tire les répliques et leur style. `null` : rien à dire. */
import { useEffect, useRef, useState } from "react";
import type { SubtitleCue } from "@tentacle-tv/core/generated/SubtitleCue";
import { readLocalText } from "@/offline/engineApi";
import { cuesIn } from "@/player/subtitles/useCues";

async function textAt(url: string, signal: AbortSignal, headers?: Record<string, string>): Promise<string> {
  // Un fichier de l'appareil se lit sur le disque : `fetch("file://")` n'est pas fiable sur Android.
  if (url.startsWith("file://")) return readLocalText(url) ?? "";
  return (await fetch(url, { signal, headers })).text();
}

export function useSubtitleOverlay(url: string | null, currentTime: number, headers?: Record<string, string>): SubtitleCue | null {
  const cues = useRef<readonly SubtitleCue[]>([]);
  const [current, setCurrent] = useState<SubtitleCue | null>(null);
  useEffect(() => {
    cues.current = [];
    setCurrent(null);
    if (!url) return undefined;
    const giveUp = new AbortController();
    textAt(url, giveUp.signal, headers)
      .then((text) => cuesIn(text, !/^\uFEFF?\s*WEBVTT/.test(text)))
      .then((read) => { if (!giveUp.signal.aborted) cues.current = read; })
      // Un sous-titre qui ne se lit pas n'arrête rien.
      .catch(() => undefined);
    return () => giveUp.abort();
  }, [url]); // eslint-disable-line react-hooks/exhaustive-deps -- les en-têtes suivent l'adresse
  // Les répliques gardent leur identité : l'écran ne se redessine que quand elle change.
  useEffect(() => {
    if (!url) return;
    const cue = cues.current.find(({ start, end }) => currentTime >= start && currentTime < end) ?? null;
    setCurrent((was) => (was === cue ? was : cue));
  }, [currentTime, url]);
  return current;
}
