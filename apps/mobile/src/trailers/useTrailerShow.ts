/**
 * LA SÉANCE DE BANDES-ANNONCES, conduite par le moteur : la file, ce qui se lit, ce qui suit une fin ou un échec. L'écran
 * dit ce qui lui arrive (première image, fin, échec) et fait ce qu'on lui rend.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { Linking } from "react-native";
import { askCore, readyCoreDoor, useCoreQuery } from "@tentacle-tv/api-client";
import type { TrailerShowEntry } from "@tentacle-tv/core/generated/TrailerShowEntry";
import type { TrailerStep } from "@tentacle-tv/core/generated/TrailerStep";
import { i18n } from "@tentacle-tv/shared";
import type { TrailerRoute } from "./trailerRoute";

type Play = Extract<TrailerStep, { step: "play" }>;

export interface TrailerShowState {
  /** `empty` : rien à lire pour ce titre. */
  status: "loading" | "ready" | "empty";
  entry: TrailerShowEntry | null;
  index: number;
  count: number;
  language: string | null;
  /** Ce qui se lit ; `null` : le moteur cherche encore son flux. */
  play: Play | null;
  /** Le sous-titre montré ; `null` : aucun. */
  subtitle: string | null;
  toggleSubtitle: (() => void) | null;
  previous: (() => void) | null;
  next: (() => void) | null;
  onStarted: () => void;
  onFailed: (reason: string) => void;
  onEnded: () => void;
}

export function useTrailerShow(route: TrailerRoute | null, close: () => void): TrailerShowState {
  const lang = i18n.language || "fr";
  const { data: show, status } = useCoreQuery(route ? { domain: "discovery", type: "trailerShow", target: route.target, start: route.start ?? null, lang } : null);
  const [at, setAt] = useState<number | null>(null);
  const index = at ?? show?.start ?? 0;
  const entries = show?.entries;
  const entry = entries?.[index] ?? null;
  const count = entries?.length ?? 0;
  const [play, setPlay] = useState<Play | null>(null);
  const [subtitle, setSubtitle] = useState<string | null>(null);
  const since = useRef(0);
  const language = show?.language ?? null;

  const follow = useCallback((step: TrailerStep) => {
    if (step.step === "play") { setPlay(step); setSubtitle(step.subtitle); return; }
    if (step.step === "next") { setAt(index + 1); return; }
    // L'app YouTube est le seul endroit où des publicités peuvent paraître : on n'y va qu'au bout.
    if (step.step === "outside") void Linking.openURL(step.url).catch(() => undefined);
    close();
  }, [index, close]);

  const latest = useRef(follow);
  latest.current = follow;
  // Une relecture de la file rend une liste neuve : seule l'identité de la vidéo relance son flux.
  const key = entry?.key;
  const shown = useRef(entry);
  shown.current = entry;
  useEffect(() => {
    const now = shown.current;
    const door = readyCoreDoor();
    if (!key || !now || !door) return undefined;
    let left = false;
    since.current = Date.now();
    setPlay(null);
    void askCore(door, { domain: "discovery", type: "trailerOpen", playback: now.playback, version: now.version, language, place: { index, count } }).then((answer) => {
      if (left) return;
      latest.current(answer.ok ? answer.data : index + 1 < count ? { step: "next" } : { step: "close" });
    });
    return () => { left = true; };
  }, [key, index, count, language]);

  const tell = useCallback((failure: string | null) => {
    const now = shown.current;
    const door = readyCoreDoor();
    if (!now || !door) return;
    const ms = Date.now() - since.current;
    if (failure === null) { void askCore(door, { domain: "discovery", type: "trailerStarted", playback: now.playback, ms }); return; }
    void askCore(door, { domain: "discovery", type: "trailerFailed", playback: now.playback, ms, reason: failure, place: { index, count } })
      .then((answer) => { if (shown.current?.key === now.key) latest.current(answer.ok ? answer.data : { step: "close" }); });
  }, [index, count]);

  const ended = useCallback(() => {
    const now = shown.current;
    const door = readyCoreDoor();
    if (!now || !door) return;
    void askCore(door, { domain: "discovery", type: "trailerEnded", place: { index, count } })
      .then((answer) => { if (shown.current?.key === now.key) latest.current(answer.ok ? answer.data : { step: "close" }); });
  }, [index, count]);

  const offered = play?.offered ?? null;
  const toggle = useCallback(() => {
    const picked = subtitle ? null : offered;
    setSubtitle(picked);
    const door = readyCoreDoor();
    if (door) void askCore(door, { domain: "discovery", type: "trailerSubtitle", lang: picked });
  }, [subtitle, offered]);

  return {
    status: !route || status === "refused" || (show && count === 0) ? "empty" : show ? "ready" : "loading",
    entry, index, count, language, play, subtitle,
    toggleSubtitle: offered ? toggle : null,
    previous: index > 0 ? () => setAt(index - 1) : null,
    next: index + 1 < count ? () => setAt(index + 1) : null,
    onStarted: useCallback(() => tell(null), [tell]),
    onFailed: useCallback((reason: string) => tell(reason), [tell]),
    onEnded: ended,
  };
}
