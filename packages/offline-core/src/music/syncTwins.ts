/**
 * Octave — la version BIBLIOTHÈQUE d'un titre d'ailleurs gardé, lue dans la playlist elle-même (règle pure, portage
 * de `core/…/octave/offline/sync_twins.rs`, que le bureau a depuis la vague 4K) : une playlist gardée tenait un titre
 * de l'extension (`ext:…`) ; relue, elle ne le cite plus mais porte un titre de la bibliothèque qui est le MÊME
 * morceau (`sameRecording`) — l'extension l'a fait entrer dans Jellyfin. Ce titre est son jumeau : la tenue à jour
 * garde la version d'aujourd'hui PUIS retire l'ancienne copie (`syncPlan.ts`, règle 2).
 *
 * Damien, 10/12 (mobile 1.40.0) : sans elle, un passage qui n'avait pas le jumeau (`music:resolved` manqué,
 * application en arrière-plan) voyait le titre d'ailleurs « retiré » de sa playlist et effaçait sa copie aussitôt,
 * avant que la version Jellyfin soit sur l'appareil. Un titre d'ailleurs encore cité par sa playlist n'a pas de
 * jumeau ; un morceau qui en vaut deux n'en reçoit aucun.
 */

import type { MusicTrack } from "@tentacle-tv/shared/music";
import { sameRecording } from "@tentacle-tv/shared/octave";
import type { KeptMusicCollection, KeptMusicTrack } from "../core/musicLibrary";
import { keptToTrack } from "./deviceModel";

const noLocal = (): null => null;
const isLibrary = (track: MusicTrack): boolean => !!track.jellyfinId && track.availability === "library";

/** Les jumeaux lus dans les playlists relues (`playlists` : par clé de collection), clé `ext:` → titre de la bibliothèque. */
export function twinsInPlaylists(
  kept: readonly KeptMusicTrack[],
  collections: readonly KeptMusicCollection[],
  playlists: ReadonlyMap<string, readonly MusicTrack[]>,
): Map<string, MusicTrack> {
  const out = new Map<string, MusicTrack>();
  for (const copy of kept) {
    if (copy.origin !== "external" || out.has(copy.trackKey)) continue;
    const own = keptToTrack(copy, noLocal);
    let found: MusicTrack | null = null;
    let cited = false;
    for (const collection of collections) {
      if (collection.kind !== "playlist" || !collection.trackKeys.includes(copy.trackKey)) continue;
      const now = playlists.get(collection.key);
      if (!now) continue;
      if (now.some((track) => track.key === copy.trackKey)) {
        cited = true;
        break;
      }
      const same = now.filter((track) => isLibrary(track) && sameRecording(own, track));
      if (same.length === 1) found ??= same[0]!;
    }
    if (found && !cited) out.set(copy.trackKey, found);
  }
  return out;
}
