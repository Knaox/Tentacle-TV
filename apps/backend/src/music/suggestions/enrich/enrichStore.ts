/**
 * Octave — l'état d'Enrichir gardé par Tentacle (`music_playlist_enrich`) : par COMPTE et par PLAYLIST, la bascule
 * et les suggestions tirées (avec leur place). Les écritures d'un même couple compte + playlist passent l'une
 * après l'autre (`serialized`) : un geste et la fin d'un tirage ne s'écrasent pas.
 */

import { getPrisma } from "../../../services/db";
import { normalizeId } from "../../jellyfin/musicJellyfin";
import type { StoredSuggestion } from "./enrichRules";

export interface EnrichRecord {
  userId: string;
  playlistId: string;
  enabled: boolean;
  suggestions: StoredSuggestion[];
  /** Les clés des tirages d'avant. */
  recent: string[];
  /** Le dernier tirage (ms) ; `null` : jamais tiré. */
  drawnAt: number | null;
}

function parseList<T>(json: string, keep: (item: unknown) => item is T): T[] {
  try {
    const raw: unknown = JSON.parse(json);
    return Array.isArray(raw) ? raw.filter(keep) : [];
  } catch {
    return [];
  }
}

function isStored(item: unknown): item is StoredSuggestion {
  if (!item || typeof item !== "object") return false;
  const s = item as Partial<StoredSuggestion>;
  return typeof s.id === "string" && typeof s.key === "string" && typeof s.identity === "string" && !!s.track && typeof s.track === "object"
    && (s.after === null || typeof s.after === "string") && typeof s.plays === "number" && typeof s.kept === "boolean";
}

const isText = (item: unknown): item is string => typeof item === "string";

export function emptyRecord(userId: string, playlistId: string): EnrichRecord {
  return { userId: normalizeId(userId), playlistId: normalizeId(playlistId), enabled: false, suggestions: [], recent: [], drawnAt: null };
}

export async function readEnrich(userId: string, playlistId: string): Promise<EnrichRecord | null> {
  const row = await getPrisma().musicPlaylistEnrich.findUnique({ where: { userId_playlistId: { userId: normalizeId(userId), playlistId: normalizeId(playlistId) } } });
  if (!row) return null;
  return {
    userId: row.userId,
    playlistId: row.playlistId,
    enabled: row.enabled,
    suggestions: parseList(row.suggestionsJson, isStored),
    recent: parseList(row.recentJson, isText),
    drawnAt: row.drawnAt ? row.drawnAt.getTime() : null,
  };
}

export async function writeEnrich(record: EnrichRecord): Promise<void> {
  const data = {
    enabled: record.enabled,
    suggestionsJson: JSON.stringify(record.suggestions),
    recentJson: JSON.stringify(record.recent),
    drawnAt: record.drawnAt === null ? null : new Date(record.drawnAt),
  };
  const where = { userId_playlistId: { userId: record.userId, playlistId: record.playlistId } };
  await getPrisma().musicPlaylistEnrich.upsert({ where, create: { userId: record.userId, playlistId: record.playlistId, ...data }, update: data });
}

/** Les playlists ENRICHIES de ce compte (pour compter une écoute complète d'un de leurs titres suggérés). */
export async function enabledEnrichOf(userId: string): Promise<EnrichRecord[]> {
  const rows = await getPrisma().musicPlaylistEnrich.findMany({ where: { userId: normalizeId(userId), enabled: true } });
  return rows.map((row) => ({
    userId: row.userId,
    playlistId: row.playlistId,
    enabled: row.enabled,
    suggestions: parseList(row.suggestionsJson, isStored),
    recent: parseList(row.recentJson, isText),
    drawnAt: row.drawnAt ? row.drawnAt.getTime() : null,
  }));
}

/** La playlist n'existe plus pour ce compte : son état part avec elle. */
export async function forgetEnrich(userId: string, playlistId: string): Promise<void> {
  await getPrisma().musicPlaylistEnrich.deleteMany({ where: { userId: normalizeId(userId), playlistId: normalizeId(playlistId) } });
}

const queues = new Map<string, Promise<unknown>>();

/** Une tâche à la fois par compte + playlist (lire, changer, écrire). */
export function serialized<T>(userId: string, playlistId: string, task: () => Promise<T>): Promise<T> {
  const key = `${normalizeId(userId)}|${normalizeId(playlistId)}`;
  const previous = queues.get(key) ?? Promise.resolve();
  const next = previous.then(task, task);
  const tail = next.catch(() => undefined);
  queues.set(key, tail);
  void tail.then(() => {
    if (queues.get(key) === tail) queues.delete(key);
  });
  return next;
}
