/**
 * Octave — le TIRAGE d'Enrichir : d'après les titres de la playlist (les plus écoutés pèsent le plus), des titres
 * suggérés (bibliothèque et extensions, `suggestService.ts`) et une place tirée pour chacun. Un tirage par compte
 * et par playlist à la fois ; sa fin s'écrit et s'annonce (`music:enrich`) — l'appelant peut ne pas l'attendre.
 */

import { randomBytes } from "crypto";
import type { JellyfinUser } from "../../../middleware/auth";
import { libraryTrackKey } from "../../contract/musicKeys";
import { enrichSuggestionCount, SUGGESTION_SEEDS_MAX } from "../../contract/musicSuggestions";
import { sendMusicEvent } from "../../events/musicSend";
import { normalizeId } from "../../jellyfin/musicJellyfin";
import { playlistEntries } from "../../playlists/playlistJellyfin";
import type { UserView } from "../../view/viewContext";
import { trackIdentity } from "../suggestRules";
import { suggestTracks } from "../suggestService";
import { enrichSeeds, pickAnchors, rememberRecent, type StoredSuggestion } from "./enrichRules";
import { emptyRecord, readEnrich, serialized, writeEnrich } from "./enrichStore";

export interface DrawContext {
  view: UserView;
  user: JellyfinUser;
  playlistId: string;
  /** Le compte au nom duquel la playlist se lit (le propriétaire, pour un membre). */
  readerId: string;
}

const inflight = new Map<string, Promise<void>>();
const keyOf = (userId: string, playlistId: string) => `${normalizeId(userId)}|${normalizeId(playlistId)}`;

export function isDrawing(userId: string, playlistId: string): boolean {
  return inflight.has(keyOf(userId, playlistId));
}

/** Les autres appareils du compte (et celui-ci) relisent l'état d'Enrichir de cette playlist. */
export function tellEnrich(userId: string, playlistId: string): void {
  sendMusicEvent([userId], { type: "music:enrich", playlistId: normalizeId(playlistId) });
}

/**
 * Tire de quoi compléter la playlist : `fresh` (« Autres suggestions ») remplace les suggestions non gardées — leurs
 * clés rejoignent celles qu'on ne repropose pas tout de suite ; sinon les suggestions présentes restent et seules
 * les places manquantes sont tirées.
 */
async function draw(ctx: DrawContext, fresh: boolean): Promise<void> {
  const entries = await playlistEntries(ctx.readerId, ctx.playlistId);
  if (!entries) return;
  const entryKeys = entries.map((e) => libraryTrackKey(e.itemId));
  const before = (await readEnrich(ctx.view.userId, ctx.playlistId)) ?? emptyRecord(ctx.view.userId, ctx.playlistId);
  const kept = fresh ? before.suggestions.filter((s) => s.kept) : before.suggestions;
  const recent = fresh ? rememberRecent(before.recent, before.suggestions.filter((s) => !s.kept).map((s) => s.key)) : before.recent;
  const wanted = enrichSuggestionCount(entries.length) - kept.length;
  const found = wanted <= 0
    ? []
    : (await suggestTracks({
        view: ctx.view,
        user: ctx.user,
        purpose: "enrich",
        seeds: enrichSeeds(entries.map((e) => ({ key: libraryTrackKey(e.itemId), plays: e.plays.plays })), SUGGESTION_SEEDS_MAX),
        // Toute la playlist, ce qui est déjà suggéré, et les tirages d'avant.
        exclude: [...entryKeys, ...kept.map((s) => s.key), ...recent],
        excludeIdentities: kept.map((s) => s.identity),
        count: wanted,
        playlistId: null,
      })).tracks;
  const anchors = pickAnchors(entryKeys, found.length);
  const drawn: StoredSuggestion[] = found.map((track, index) => ({
    id: `s${randomBytes(5).toString("hex")}`,
    key: track.key,
    identity: trackIdentity(track.title, track.artists[0]?.name),
    track,
    after: anchors[index] ?? null,
    plays: 0,
    kept: false,
  }));
  await serialized(ctx.view.userId, ctx.playlistId, async () => {
    // L'état a pu changer pendant le tirage (une suggestion retirée, la bascule coupée) : on repart de lui.
    const now = (await readEnrich(ctx.view.userId, ctx.playlistId)) ?? emptyRecord(ctx.view.userId, ctx.playlistId);
    const stillThere = new Set(now.suggestions.map((s) => s.id));
    const base = kept.filter((s) => stillThere.has(s.id)).map((s) => now.suggestions.find((n) => n.id === s.id) ?? s);
    await writeEnrich({ ...now, suggestions: [...base, ...drawn], recent, drawnAt: Date.now() });
  });
  tellEnrich(ctx.view.userId, ctx.playlistId);
}

/** Lance un tirage (ou rejoint celui en cours) ; la promesse ne rejette jamais. */
export function startDraw(ctx: DrawContext, fresh: boolean): Promise<void> {
  const key = keyOf(ctx.view.userId, ctx.playlistId);
  const running = inflight.get(key);
  if (running) return running;
  const task = draw(ctx, fresh)
    .catch((error) => console.warn("[music] tirage d'Enrichir manqué :", (error as Error).message))
    .finally(() => inflight.delete(key));
  inflight.set(key, task);
  return task;
}

/** Attend la fin du tirage, `waitMs` au plus : `true` s'il est fini. */
export async function awaitDraw(task: Promise<void>, waitMs: number): Promise<boolean> {
  let timer: NodeJS.Timeout | undefined;
  const late = new Promise<false>((resolve) => {
    timer = setTimeout(() => resolve(false), waitMs);
    timer.unref?.();
  });
  const done = await Promise.race([task.then(() => true as const), late]);
  if (timer) clearTimeout(timer);
  return done;
}
