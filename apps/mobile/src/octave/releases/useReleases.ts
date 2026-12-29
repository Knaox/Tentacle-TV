/**
 * Octave mobile — l'import d'une sortie, tenu par le MOTEUR (`octave.releases`) : il trie, lit les fichiers par leur adresse, les
 * envoie, reprend après une coupure, suit la lecture, et range le tout dans une playlist si on le lui demande. Ici on lui
 * passe les gestes, et on montre le pas où il en est (`octave.releasesChanged`).
 */
import { useSyncExternalStore } from "react";
import { askOrRefuse, askCore, onCoreDoorReady, useCoreQuery } from "@tentacle-tv/api-client";
import type { OctaveReleaseAct } from "@tentacle-tv/core/generated/octave/OctaveReleaseAct";
import type { OctaveReleaseFile } from "@tentacle-tv/core/generated/octave/OctaveReleaseFile";
import type { OctaveReleaseLink } from "@tentacle-tv/core/generated/octave/OctaveReleaseLink";
import type { OctaveReleaseLot } from "@tentacle-tv/core/generated/octave/OctaveReleaseLot";
import type { OctaveReleasesView } from "@tentacle-tv/core/generated/octave/OctaveReleasesView";

const IDLE: OctaveReleasesView = { release: null, into: null };
let now = IDLE;
let following = false;
const watchers = new Set<() => void>();
/** Qui veut entendre chaque pas (un avis, feuille refermée) : l'état d'avant, puis celui d'après. */
const followers = new Set<(before: OctaveReleasesView, after: OctaveReleasesView) => void>();

function show(next: OctaveReleasesView): void {
  const before = now;
  now = next;
  watchers.forEach((tell) => tell());
  followers.forEach((follow) => follow(before, next));
}

/** Un seul abonnement pour toute l'app : un import continue, feuille fermée, page quittée. */
function follow(): void {
  if (following) return;
  following = true;
  onCoreDoorReady((door) => {
    door.subscribe((event) => {
      if (event.domain === "octave" && event.type === "releasesChanged") show(event.view);
    });
    // Le JavaScript rechargé retrouve l'import où il en est.
    void askCore(door, { domain: "octave", type: "releases" }).then((told) => {
      if (told.ok && (told.data.now.release || told.data.now.into)) show(told.data.now);
    });
  });
}

function subscribe(tell: () => void): () => void {
  follow();
  watchers.add(tell);
  return () => {
    watchers.delete(tell);
  };
}

const read = () => now;

/** Où en est l'import. */
export const useReleasesNow = (): OctaveReleasesView => useSyncExternalStore(subscribe, read, read);

/** Prévenu à chaque pas ; rend de quoi se taire. */
export function followReleases(tell: (before: OctaveReleasesView, after: OctaveReleasesView) => void): () => void {
  follow();
  followers.add(tell);
  return () => {
    followers.delete(tell);
  };
}

const NO_SOURCES: readonly string[] = [];
const offered = { domain: "octave", type: "releases" } as const;

/** Ce que l'extension sait importer (`bandcamp`, `files`) ; vide : aucune entrée « Importer ». */
export const useReleaseSources = (): readonly string[] => useCoreQuery(offered, { select: (told) => told.sources }).data ?? NO_SOURCES;

/** Des fichiers du téléphone peuvent entrer dans une playlist. */
export const useFilesInto = (): boolean => useCoreQuery(offered, { select: (told) => told.filesInto }).data ?? false;

/** Un geste ; faux : refusé, ou un import travaille déjà. */
export const actOnReleases = (act: OctaveReleaseAct): Promise<boolean> =>
  askOrRefuse({ domain: "octave", type: "releaseAct", ...act }).catch(() => false);

/** Ce qui part d'un choix de fichiers. */
export async function sortFiles(files: readonly OctaveReleaseFile[]): Promise<OctaveReleaseLot | null> {
  const ruled = await askOrRefuse({ domain: "octave", type: "releaseRule", op: "lot", files: [...files] }).catch(() => null);
  return ruled?.op === "lot" ? ruled.lot : null;
}

/** Le lien de sortie d'un texte ; `undefined` : on ne sait pas encore. */
export function useReleaseLink(text: string): OctaveReleaseLink | null | undefined {
  const typed = text.trim();
  const ruled = useCoreQuery(typed ? { domain: "octave", type: "releaseRule", op: "link", text: typed } : null).data;
  if (!typed) return null;
  return ruled?.op === "link" ? ruled.link : undefined;
}
