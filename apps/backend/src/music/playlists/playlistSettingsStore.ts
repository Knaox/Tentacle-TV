/**
 * Octave — les réglages d'une PLAYLIST gardés par Tentacle (`music_playlist_settings`, vague 4L) : où entrent ses
 * nouveaux titres (`newTracksPlace.ts`). Une ligne absente, ou une base qui ne répond pas : le défaut, en tête.
 */

import type { MusicNewTracksPlace } from "../contract/musicTypes";
import { getPrisma } from "../../services/db";
import { DEFAULT_NEW_TRACKS, parseNewTracks } from "./newTracksPlace";

function key(playlistId: string): string {
  return playlistId.replace(/-/g, "").toLowerCase();
}

export async function readNewTracks(playlistId: string): Promise<MusicNewTracksPlace> {
  try {
    const row = await getPrisma().musicPlaylistSettings.findUnique({ where: { playlistId: key(playlistId) }, select: { newTracks: true } });
    return parseNewTracks(row?.newTracks) ?? DEFAULT_NEW_TRACKS;
  } catch (error) {
    console.warn("[music] réglage « nouveaux titres » illisible, en tête :", (error as Error).message);
    return DEFAULT_NEW_TRACKS;
  }
}

/** Le réglage de plusieurs playlists (la liste du compte) : une requête. */
export async function readNewTracksMany(playlistIds: readonly string[]): Promise<Map<string, MusicNewTracksPlace>> {
  const out = new Map<string, MusicNewTracksPlace>(playlistIds.map((id) => [key(id), DEFAULT_NEW_TRACKS]));
  if (playlistIds.length === 0) return out;
  try {
    const rows = await getPrisma().musicPlaylistSettings.findMany({ where: { playlistId: { in: [...out.keys()] } }, select: { playlistId: true, newTracks: true } });
    for (const row of rows) out.set(row.playlistId, parseNewTracks(row.newTracks) ?? DEFAULT_NEW_TRACKS);
  } catch (error) {
    console.warn("[music] réglages « nouveaux titres » illisibles, en tête :", (error as Error).message);
  }
  return out;
}

export async function saveNewTracks(playlistId: string, place: MusicNewTracksPlace): Promise<void> {
  const id = key(playlistId);
  await getPrisma().musicPlaylistSettings.upsert({ where: { playlistId: id }, create: { playlistId: id, newTracks: place }, update: { newTracks: place } });
}

/** La playlist supprimée : ses réglages partent avec elle. */
export async function forgetPlaylistSettings(playlistId: string): Promise<void> {
  await getPrisma().musicPlaylistSettings.deleteMany({ where: { playlistId: key(playlistId) } });
}
