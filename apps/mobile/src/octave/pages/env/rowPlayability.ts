/**
 * Octave mobile — un titre se lit-il ? Le moteur le dit dans la rangée (`playability`, posé sur toute liste qu'il rend), et ce
 * qu'il apprend ensuite (son sondage, un refus au moment de lire) arrive par `octave.playabilityLearned` : seule la rangée
 * visée se redessine. Un titre gardé sur l'appareil se lit depuis son fichier, quoi que sa source en dise.
 */
import { useCallback, useEffect, useMemo, useSyncExternalStore } from "react";
import { askCore, onCoreDoorReady, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { OctaveLearnedPlayability } from "@tentacle-tv/core/generated/octave/OctaveLearnedPlayability";
import type { TrackPlayability } from "@tentacle-tv/core/generated/octave/TrackPlayability";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { trackPlayability } from "@tentacle-tv/shared/octave";
import { keptMusicStore, subscribeKeptMusic } from "../../offline/keptMusic";

export type RowPlayability = TrackPlayability;

/** Ce que le moteur ajoute à un titre ; absent : la rangée ne vient pas de lui (une copie gardée, l'historique). */
interface DressedTrack {
  playability?: TrackPlayability | null;
}

const READS: RowPlayability = { state: "playable", reason: null, greyed: false };

/** Au-delà, les plus anciens sont oubliés : la prochaine liste les redira. */
const LEARNED_MAX = 2_000;
const learned = new Map<string, RowPlayability>();
const listeners = new Map<string, Set<() => void>>();

/** Ce que le moteur vient d'apprendre : gardé par titre, dit à la rangée qui le montre. */
export function learnRows(states: readonly OctaveLearnedPlayability[]): void {
  for (const { key, playability } of states) {
    learned.delete(key);
    learned.set(key, playability);
  }
  while (learned.size > LEARNED_MAX) learned.delete(learned.keys().next().value as string);
  for (const { key } of states) for (const listener of [...(listeners.get(key) ?? [])]) listener();
}

function onRow(key: string, listener: () => void): () => void {
  const mine = listeners.get(key) ?? new Set();
  listeners.set(key, mine.add(listener));
  return () => {
    mine.delete(listener);
    if (mine.size === 0) listeners.delete(key);
  };
}

const kept = (key: string): boolean => keptMusicStore.completeTrack(key) !== null;

/** TRANSITION : une rangée que le moteur n'a pas rendue dit encore elle-même ce que l'extension avait dit d'elle. */
const said = new WeakMap<MusicTrack, RowPlayability>();

function saidByTrack(track: MusicTrack): RowPlayability {
  const known = said.get(track) ?? (trackPlayability(track) as RowPlayability);
  said.set(track, known);
  return known;
}

/** L'état d'un titre maintenant ; `null` : pas un titre (une carte d'album). */
export function playabilityOf(track: MusicTrack | null): RowPlayability {
  if (!track || track.jellyfinId || kept(track.key)) return READS;
  const { playability } = track as MusicTrack & DressedTrack;
  return learned.get(track.key) ?? (playability === undefined ? saidByTrack(track) : (playability ?? READS));
}

/** Grisé et jamais lancé. */
export const isRowGreyed = (track: MusicTrack): boolean => playabilityOf(track).greyed;

/** L'état d'UNE rangée : elle ne se redessine que s'il change. */
export function useRowPlayability(track: MusicTrack | null): RowPlayability {
  const key = track?.key ?? "";
  const subscribe = useCallback((listener: () => void) => {
    const offs = [onRow(key, listener), subscribeKeptMusic(listener)];
    return () => offs.forEach((off) => off());
  }, [key]);
  const read = () => playabilityOf(track);
  return useSyncExternalStore(subscribe, read, read);
}

/** Ce que l'œil voit d'abord : le moteur n'en sonde pas plus. */
const HEAD = 20;

/** Les titres de tête dont rien n'est encore su. */
export function unknownKeys(tracks: readonly MusicTrack[]): string[] {
  const out: string[] = [];
  for (const track of tracks) {
    if (out.length >= HEAD) break;
    if (playabilityOf(track).state === "unknown") out.push(track.key);
  }
  return out;
}

/** À l'affichage d'une liste : ses titres pas encore sus sont sondés par le moteur, l'état arrive sur place. */
export function useRowsProbe(tracks: readonly MusicTrack[] | null | undefined): void {
  const signature = useMemo(() => unknownKeys(tracks ?? []).join("|"), [tracks]);
  useEffect(() => {
    if (signature === "") return;
    void whenCoreDoorSettled().then((door) => door && askCore(door, { domain: "octave", type: "probePlayability", keys: signature.split("|") }));
  }, [signature]);
}

onCoreDoorReady((door) => {
  door.subscribe((event) => {
    if (event.domain === "octave" && event.type === "playabilityLearned") learnRows(event.states);
  });
});
