/**
 * LES RÉPLIQUES d'un sous-titre que l'app dessine elle-même (le lecteur du système n'en rend aucun) : le fichier se lit ici,
 * le moteur en tire les répliques et leur style. Une piste déjà lue ne se relit pas en y revenant.
 */
import { useEffect, useState } from "react";
import { askCore, readyCoreDoor } from "@tentacle-tv/api-client";
import type { PlayerSubtitle } from "@tentacle-tv/core/generated/PlayerSubtitle";
import type { PlayerSubtitleFile } from "@tentacle-tv/core/generated/PlayerSubtitleFile";
import type { SubtitleCue } from "@tentacle-tv/core/generated/SubtitleCue";
import { readLocalText } from "@/offline/engineApi";

const NONE: readonly SubtitleCue[] = [];

async function textOf(url: string, signal: AbortSignal): Promise<string> {
  // `fetch` d'un fichier de l'appareil n'est pas fiable sur Android.
  if (url.startsWith("/")) return readLocalText(`file://${encodeURI(url)}`) ?? "";
  const response = await fetch(url, { signal });
  return response.ok ? response.text() : "";
}

async function readCues(file: PlayerSubtitleFile, signal: AbortSignal): Promise<readonly SubtitleCue[]> {
  const door = readyCoreDoor();
  if (!door) return NONE;
  let vtt = await textOf(file.url, signal);
  if (file.codec === "srt" || file.codec === "subrip") {
    const converted = await askCore(door, { domain: "playback", type: "srtToVtt", srt: vtt });
    vtt = converted.ok ? converted.data : "";
  }
  const cues = await askCore(door, { domain: "playback", type: "parseVttCues", vtt });
  return cues.ok ? cues.data : NONE;
}

export function useCues(subtitle: PlayerSubtitle, files: readonly PlayerSubtitleFile[]): readonly SubtitleCue[] {
  const file = subtitle.kind === "file" ? files.find((known) => known.key === subtitle.key) : undefined;
  const [read, setRead] = useState<{ url: string; cues: readonly SubtitleCue[] } | null>(null);
  const url = file?.url;
  useEffect(() => {
    if (!file) return;
    const giveUp = new AbortController();
    readCues(file, giveUp.signal).then(
      (cues) => { if (!giveUp.signal.aborted) setRead({ url: file.url, cues }); },
      // Un sous-titre qui ne se lit pas n'arrête pas le film.
      () => undefined,
    );
    return () => giveUp.abort();
  }, [url]); // eslint-disable-line react-hooks/exhaustive-deps
  return file && read && read.url === url ? read.cues : NONE;
}
