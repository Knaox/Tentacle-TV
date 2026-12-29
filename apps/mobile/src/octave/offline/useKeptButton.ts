/**
 * Octave (mobile) — « Garder », sur la page ouverte d'une collection. La page donne les clés de ses titres au moteur, une fois
 * (`octave.kept › follow`) ; il dit où elle en est, puis chaque changement (`octave.keptButton`), jusqu'à ce qu'elle se ferme.
 */
import { useEffect, useMemo, useState } from "react";
import { useCoreEvent } from "@tentacle-tv/api-client";
import type { KeptButton } from "@tentacle-tv/core/generated/octave/KeptButton";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { isRowGreyed } from "../pages/env/rowPlayability";
import { askKept } from "./askKept";

export function useKeptButton(key: string, tracks: readonly MusicTrack[]): KeptButton | null {
  const [button, setButton] = useState<KeptButton | null>(null);
  // Une liste rendue à neuf avec les mêmes titres n'est pas une autre page.
  const signature = useMemo(() => JSON.stringify({ keys: tracks.map((track) => track.key), silent: tracks.filter(isRowGreyed).map((track) => track.key) }), [tracks]);
  useEffect(() => {
    let alive = true;
    void askKept<"follow">({ what: "follow", key, ...(JSON.parse(signature) as { keys: string[]; silent: string[] }) }).then((told) => alive && setButton(told), () => undefined);
    return () => {
      alive = false;
      void askKept<"unfollow">({ what: "unfollow", key }).catch(() => undefined);
    };
  }, [key, signature]);
  useCoreEvent("octave", "keptButton", ({ news }) => {
    if (news.key === key) setButton(news.button);
  });
  return button;
}
