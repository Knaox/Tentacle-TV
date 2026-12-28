/**
 * LA DERNIÈRE ÉCOUTE, gardée sur l'appareil pour le widget : il la reprend même app fermée, même après « Quitter ». Écrite quand le
 * titre change, app réveillée, jamais au fil de la position. Un compte à la fois : un autre l'efface. Pur, le stockage est passé.
 */
import type { SavedPlayback } from "@tentacle-tv/core/generated/octave/SavedPlayback";

/** Clé de stockage : elle ne se renomme jamais. */
export const WIDGET_KEY = "tentacle_octave_widget";
/** Autant de titres autour du titre en cours. */
export const KEPT_TRACKS = 100;
const RECENT_MAX = 8;

export interface KeptListening {
  owner: string;
  playback: SavedPlayback | null;
  /** Les playlists écoutées, la dernière d'abord : l'ordre du widget. */
  recent: string[];
}

export interface TextStorage {
  getItem(key: string): string | null;
  setItem(key: string, value: string): void;
  removeItem(key: string): void;
}

export function readListening(storage: TextStorage, owner: string): KeptListening | null {
  try {
    const kept = JSON.parse(storage.getItem(WIDGET_KEY) ?? "null") as KeptListening | null;
    return kept && kept.owner === owner && Array.isArray(kept.recent) ? kept : null;
  } catch {
    return null;
  }
}

/** Le compte dont une écoute est gardée ; `null` : aucune. */
export function listeningOwner(storage: TextStorage): string | null {
  try {
    return (JSON.parse(storage.getItem(WIDGET_KEY) ?? "null") as KeptListening | null)?.owner ?? null;
  } catch {
    return null;
  }
}

/** Ce compte a quelque chose sur l'écran d'accueil (ses playlists), même sans écoute gardée : un autre l'effacera. */
export function claimWidget(storage: TextStorage, owner: string): void {
  if (!readListening(storage, owner)) storage.setItem(WIDGET_KEY, JSON.stringify({ owner, playback: null, recent: [] } satisfies KeptListening));
}

const PLAYLIST = /^playlist:(.+)$/;

export function keepListening(storage: TextStorage, owner: string, playback: SavedPlayback): KeptListening {
  const before = readListening(storage, owner)?.recent ?? [];
  const playlist = PLAYLIST.exec(playback.contextId ?? "")?.[1];
  const recent = playlist ? [playlist, ...before.filter((id) => id !== playlist)].slice(0, RECENT_MAX) : before;
  const kept = { owner, playback, recent };
  storage.setItem(WIDGET_KEY, JSON.stringify(kept));
  return kept;
}

/**
 * L'écoute au titre que le widget montre : app derrière, le son a pu enchaîner sans que cette page le note. Un titre inconnu
 * (file plus longue que ce qu'on garde) : là où l'on en était.
 */
export function atTrack(playback: SavedPlayback, key: string | null): SavedPlayback {
  const cursor = playback.tracks.findIndex((track) => track.key === key);
  return cursor < 0 || cursor === playback.cursor ? playback : { ...playback, cursor, positionMs: 0 };
}

/** Les dernières écoutées devant, le reste dans l'ordre du compte. */
export function recentFirst<T>(items: readonly T[], recent: readonly string[], idOf: (item: T) => string): T[] {
  const rank = new Map(recent.map((id, i) => [id, i]));
  return [...items].sort((a, b) => (rank.get(idOf(a)) ?? recent.length) - (rank.get(idOf(b)) ?? recent.length));
}
