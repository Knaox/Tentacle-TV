/**
 * Octave mobile — les GESTES sur des titres, d'où qu'ils soient montrés : aimer, ajouter à une playlist, en créer une avec eux.
 * Le moteur les fait (`core/…/octave/gestures`) : il sait ce que ce compte peut prendre d'ailleurs, compte les doublons, choisit
 * la place, et montre l'effet avant la réponse du serveur. Ici, les mots, et la question quand il en faut une.
 */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { TFunction } from "i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { OctaveGestureRefusal } from "@tentacle-tv/core/generated/octave/OctaveGestureRefusal";
import type { OctavePlaylistAddTold } from "@tentacle-tv/core/generated/octave/OctavePlaylistAddTold";
import type { OctaveTrackGestures } from "@tentacle-tv/core/generated/octave/OctaveTrackGestures";
import type { MusicPlaylist, MusicTrack } from "@tentacle-tv/shared/music";
import { showNotice } from "../pages/env/notices";
import { askDuplicates } from "./duplicateAsk";
import { heartOf, setHeart } from "./hearts";
import { octaveAsk } from "./octaveAsk";

export interface TrackGestures {
  canLike: (track: MusicTrack) => boolean;
  /** `quiet` : pas d'avis par titre (un geste groupé dit le sien). */
  toggleLike: (track: MusicTrack, options?: { quiet?: boolean }) => void;
  canAddToPlaylist: (track: MusicTrack) => boolean;
  /** Vrai : entrés. Des doublons se demandent d'abord. */
  addToPlaylist: (tracks: readonly MusicTrack[], playlist: Pick<MusicPlaylist, "jellyfinId" | "name">) => Promise<boolean>;
  /** « Nouvelle playlist », ces titres dedans. */
  createPlaylistWith: (tracks: readonly MusicTrack[], name: string) => Promise<boolean>;
}

/** Tant que le moteur n'a pas répondu : les titres de la bibliothèque seulement. */
const LIBRARY_ONLY: OctaveTrackGestures = { pluginId: null, like: false, unlike: false, addToPlaylist: false };

export const inLibrary = (track: MusicTrack): boolean => track.availability === "library" && track.jellyfinId !== null;
export const isLiked = (track: MusicTrack): boolean => heartOf(track.key) ?? track.favorite;

/** Un refus, en mots simples ; la limite du jour dit son nombre. `t` : l'espace `music`. */
export function showRefusal(refusal: OctaveGestureRefusal | null, t: TFunction): void {
  if (refusal?.reason === "quota" && refusal.dailyLimit !== null) showNotice("error", t("rights.quotaReached", { count: refusal.dailyLimit }), { title: t("rights.quotaTitle") });
  else showNotice("error", t(`refusal.${refusal?.reason ?? "failed"}`), { title: t("refusal.title") });
}

/** Un geste fait ; quand on approche de la limite du jour, ce qu'il en reste. */
function showDone(message: string, left: number | null, t: TFunction): void {
  if (left === null) showNotice("success", message);
  else showNotice("success", t("rights.remaining", { count: left }), { title: message });
}

/** Le dernier cœur parti pour chaque titre : deux touchers de suite partent dans l'ordre, le dernier l'emporte. */
const leaving = new Map<string, Promise<unknown>>();

async function like(track: MusicTrack, quiet: boolean, t: TFunction): Promise<void> {
  const { key } = track;
  const liked = !isLiked(track);
  setHeart(key, liked);
  const before = leaving.get(key);
  const sent = (async () => {
    await before;
    return octaveAsk({ type: "trackLike", track: { ...track }, liked });
  })();
  leaving.set(key, sent);
  const told = await sent;
  if (leaving.get(key) === sent) leaving.delete(key);
  if (!told?.done) {
    // Sans moteur, personne d'autre ne le déferait.
    setHeart(key, !liked);
    showRefusal(told?.refusal ?? null, t);
  } else if (told.pending && !quiet) showDone(t("track.likedPending"), told.left, t);
}

function showAdded(told: OctavePlaylistAddTold, name: string, many: boolean, t: TFunction): boolean {
  if (told.refusal) {
    showRefusal(told.refusal, t);
    return false;
  }
  if (told.added === 0) return false;
  const waits = told.waiting > 0;
  showDone(many ? t(waits ? "selection.addedPending" : "selection.added", { count: told.added, name }) : t(waits ? "playlist.addedPending" : "playlist.added", { name }), told.left, t);
  return true;
}

async function add(tracks: readonly MusicTrack[], playlist: Pick<MusicPlaylist, "jellyfinId" | "name">, t: TFunction): Promise<boolean> {
  const ask = { type: "playlistAdd" as const, playlistId: playlist.jellyfinId, tracks: tracks.map((track) => ({ ...track })) };
  let told = await octaveAsk(ask);
  if (told?.asks) {
    const { duplicates, total } = told;
    const choice = await askDuplicates({ title: tracks.length === 1 ? tracks[0]!.title : null, duplicates, total, playlist: playlist.name });
    if (choice === "cancel") return false;
    told = await octaveAsk({ ...ask, duplicates: choice });
  }
  if (!told) {
    showRefusal(null, t);
    return false;
  }
  return showAdded(told, playlist.name, tracks.length > 1, t);
}

async function create(tracks: readonly MusicTrack[], name: string, t: TFunction): Promise<boolean> {
  const told = await octaveAsk({ type: "playlistCreate", name, tracks: tracks.map((track) => ({ ...track })) });
  if (!told) {
    showRefusal(null, t);
    return false;
  }
  return showAdded(told.added, told.name, tracks.length > 1, t);
}

/** Les gestes d'un compte qui peut `can` ; `t` : l'espace `music`. */
export function gesturesOf(can: OctaveTrackGestures, t: TFunction): TrackGestures {
  const outside = (track: MusicTrack) => can.pluginId !== null && track.external?.pluginId === can.pluginId;
  return {
    // Sans le droit d'ajouter, plus de cœur ; sauf pour le retirer.
    canLike: (track) => inLibrary(track) || (outside(track) && (can.like || (can.unlike && isLiked(track)))),
    toggleLike: (track, options) => void like(track, options?.quiet === true, t),
    canAddToPlaylist: (track) => inLibrary(track) || (outside(track) && can.addToPlaylist),
    addToPlaylist: (tracks, playlist) => add(tracks, playlist, t),
    createPlaylistWith: (tracks, name) => create(tracks, name, t),
  };
}

export function useTrackGestures(): TrackGestures {
  const { t } = useTranslation("music");
  const can = useCoreQuery({ domain: "octave", type: "trackGestures" }).data ?? LIBRARY_ONLY;
  return useMemo(() => gesturesOf(can, t), [can, t]);
}
