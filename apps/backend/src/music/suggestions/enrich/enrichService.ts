/**
 * Octave — ENRICHIR une playlist (capacité `music.enrich`, contrat `musicSuggestions.ts`) : l'état par compte et
 * par playlist, et ses gestes. Le serveur décide : la bascule n'est OFFERTE que si une extension fournit des
 * suggestions à ce compte ; les suggestions gardent leur place d'un affichage à l'autre ; rien n'est jamais écrit
 * dans la playlist de Jellyfin. À chaque lecture, l'état suit la playlist : un titre entré dans la playlist ou
 * refusé quitte les suggestions, une ancre partie est remplacée, un titre d'extension arrivé dans la bibliothèque
 * devient le titre de la bibliothèque.
 */

import type { JellyfinUser } from "../../../middleware/auth";
import { libraryTrackKey, parseTrackKey } from "../../contract/musicKeys";
import { enrichNotOffered, enrichSuggestionCount, type MusicEnrichState, type MusicEnrichSuggestion } from "../../contract/musicSuggestions";
import type { MusicTrack } from "../../contract/musicTypes";
import { rowsByIds } from "../../index/indexQueries";
import { normalizeId } from "../../jellyfin/musicJellyfin";
import { playlistAccess } from "../../playlistMembers/playlistAccess";
import { playlistEntries } from "../../playlists/playlistJellyfin";
import { matchTracks } from "../../view/matchViews";
import { tracksOf, visibleRows, type UserView } from "../../view/viewContext";
import { blockedFor, blockTrack } from "../blockStore";
import { matchQuery } from "../suggestExternal";
import { providersFor } from "../suggestProviders";
import { awaitDraw, isDrawing, startDraw, tellEnrich, type DrawContext } from "./enrichDraw";
import { providerPlays } from "./enrichPlays";
import { isKept, reanchor, withoutPresent, type StoredSuggestion } from "./enrichRules";
import { emptyRecord, forgetEnrich, readEnrich, serialized, writeEnrich, type EnrichRecord } from "./enrichStore";

export type EnrichFailure = "not_found" | "unavailable" | "not_offered" | "not_enabled";
export type EnrichOutcome = { ok: true; state: MusicEnrichState } | { ok: false; failure: EnrichFailure };

export interface EnrichCall {
  view: UserView;
  user: JellyfinUser;
  playlistId: string;
}

/** Une bascule ou « Autres suggestions » attend le tirage au plus ce temps ; au-delà : `preparing`, puis `music:enrich`. */
const DRAW_WAIT_MS = 6_000;
/** Sous la moitié du compte voulu, les places libres se retirent d'elles-mêmes — pas plus d'une fois par dix minutes. */
const REFILL_EVERY_MS = 10 * 60_000;

const fail = (failure: EnrichFailure): EnrichOutcome => ({ ok: false, failure });

interface Opened {
  draw: DrawContext;
  offered: boolean;
}

/** La playlist vue par ce compte et ce qui lui est offert ; `null` : il ne la voit pas (son état part avec elle). */
async function open(call: EnrichCall): Promise<Opened | null> {
  const access = call.view.access.mode === "none" ? null : await playlistAccess(call.view.userId, call.playlistId);
  if (!access) {
    await forgetEnrich(call.view.userId, call.playlistId).catch(() => undefined);
    return null;
  }
  const offered = (await providersFor(call.user)).length > 0;
  return { draw: { view: call.view, user: call.user, playlistId: normalizeId(call.playlistId), readerId: access.readerId }, offered };
}

/** Les titres de la bibliothèque de ces suggestions, relus dans l'index pour ce compte (son cœur, ses droits). */
async function libraryTracks(view: UserView, suggestions: readonly StoredSuggestion[]): Promise<Map<string, MusicTrack>> {
  const ids = suggestions.flatMap((s) => {
    const parsed = parseTrackKey(s.key);
    return parsed?.kind === "library" ? [normalizeId(parsed.jellyfinId)] : [];
  });
  if (ids.length === 0) return new Map();
  const rows = visibleRows(view, (await rowsByIds(ids)).values()).filter((r) => r.kind === "track");
  return new Map((await tracksOf(view, rows)).map((track) => [track.key, track]));
}

/**
 * L'état remis d'aplomb d'après la playlist d'AUJOURD'HUI, écrit s'il a changé. Rend les suggestions à servir,
 * avec leur titre à jour, et le seuil.
 */
async function settle(opened: Opened, entryKeys: readonly string[]): Promise<{ record: EnrichRecord; suggestions: MusicEnrichSuggestion[]; keepAfterPlays: number | null }> {
  const { view, user, playlistId } = opened.draw;
  const present = new Set(entryKeys);
  const blocked = await blockedFor(view.userId);
  return serialized(view.userId, playlistId, async () => {
    const record = (await readEnrich(view.userId, playlistId)) ?? emptyRecord(view.userId, playlistId);
    let list = withoutPresent(record.suggestions, { keys: new Set([...present, ...blocked.keys]), identities: blocked.identities });
    // Un titre d'extension que la bibliothèque a désormais : c'est elle qui le sert — ou il est déjà dans la playlist.
    const externals = list.filter((s) => s.track.external !== null && parseTrackKey(s.key)?.kind === "external");
    const owned = externals.length > 0 ? await matchTracks(view, externals.map((s) => matchQuery(s.track))).catch(() => new Map<string, { id: string }>()) : new Map<string, { id: string }>();
    list = list.flatMap((s) => {
      const row = owned.get(s.key);
      if (!row) return [s];
      const key = libraryTrackKey(row.id);
      return present.has(key) || list.some((other) => other.key === key) ? [] : [{ ...s, key }];
    });
    const fromLibrary = await libraryTracks(view, list);
    // Un titre de la bibliothèque que le compte ne voit plus (retiré, droits) quitte les suggestions.
    list = list.filter((s) => parseTrackKey(s.key)?.kind !== "library" || fromLibrary.has(s.key));
    const told = await providerPlays(user, list.flatMap((s) => (parseTrackKey(s.key)?.kind === "external" && s.track.external ? [s.track.external] : [])));
    list = list.map((s) => {
      const external = parseTrackKey(s.key)?.kind === "external" ? s.track.external : null;
      const plays = external ? Math.max(s.plays, told.plays.get(s.key) ?? 0) : s.plays;
      const threshold = external ? (told.thresholds.get(external.pluginId) ?? null) : told.keepAfterPlays;
      const kept = isKept(s, plays, threshold);
      return plays === s.plays && kept === s.kept ? s : { ...s, plays, kept };
    });
    const anchored = reanchor(list, entryKeys).suggestions;
    const next = { ...record, suggestions: anchored };
    if (JSON.stringify(anchored) !== JSON.stringify(record.suggestions)) await writeEnrich(next);
    const suggestions = anchored.map((s) => ({ id: s.id, track: fromLibrary.get(s.key) ?? s.track, after: s.after, plays: s.plays, keepOffline: s.kept }));
    return { record: next, suggestions, keepAfterPlays: told.keepAfterPlays };
  });
}

async function stateOf(opened: Opened): Promise<EnrichOutcome> {
  const { view, user, playlistId, readerId } = opened.draw;
  const record = (await readEnrich(view.userId, playlistId)) ?? emptyRecord(view.userId, playlistId);
  if (!opened.offered) return { ok: true, state: { ...enrichNotOffered(playlistId), enabled: record.enabled } };
  if (!record.enabled) {
    const told = await providerPlays(user, []);
    return { ok: true, state: { playlistId, offered: true, enabled: false, preparing: false, suggestions: [], keepAfterPlays: told.keepAfterPlays } };
  }
  const entries = await playlistEntries(readerId, playlistId);
  if (!entries) return fail("unavailable");
  const settled = await settle(opened, entries.map((e) => libraryTrackKey(e.itemId)));
  // Trop de places libres (titres ajoutés à la playlist, refusés) : elles se retirent seules, en fond.
  const target = enrichSuggestionCount(entries.length);
  const stale = settled.record.drawnAt === null || Date.now() - settled.record.drawnAt > REFILL_EVERY_MS;
  if (settled.suggestions.length < Math.ceil(target / 2) && stale && !isDrawing(view.userId, playlistId)) void startDraw(opened.draw, false);
  return {
    ok: true,
    state: { playlistId, offered: true, enabled: true, preparing: isDrawing(view.userId, playlistId), suggestions: settled.suggestions, keepAfterPlays: settled.keepAfterPlays },
  };
}

export async function enrichState(call: EnrichCall): Promise<EnrichOutcome> {
  const opened = await open(call);
  return opened ? stateOf(opened) : fail("not_found");
}

/** La bascule. Allumer tire les suggestions (attendues six secondes au plus) ; couper ne touche à rien d'autre. */
export async function setEnrich(call: EnrichCall, enabled: boolean): Promise<EnrichOutcome> {
  const opened = await open(call);
  if (!opened) return fail("not_found");
  if (enabled && !opened.offered) return fail("not_offered");
  const { view, playlistId } = opened.draw;
  const record = await serialized(view.userId, playlistId, async () => {
    const now = (await readEnrich(view.userId, playlistId)) ?? emptyRecord(view.userId, playlistId);
    const next = { ...now, enabled };
    await writeEnrich(next);
    return next;
  });
  // Les suggestions d'avant se retrouvent ; il n'y a tirage que s'il n'y en a aucune.
  if (enabled && record.suggestions.length === 0) await awaitDraw(startDraw(opened.draw, false), DRAW_WAIT_MS);
  tellEnrich(view.userId, playlistId);
  return stateOf(opened);
}

/** « Autres suggestions » : un nouveau tirage ; les suggestions gardées hors ligne restent. */
export async function refreshEnrich(call: EnrichCall): Promise<EnrichOutcome> {
  const opened = await open(call);
  if (!opened) return fail("not_found");
  if (!opened.offered) return fail("not_offered");
  const record = await readEnrich(opened.draw.view.userId, opened.draw.playlistId);
  if (!record?.enabled) return fail("not_enabled");
  await awaitDraw(startDraw(opened.draw, true), DRAW_WAIT_MS);
  return stateOf(opened);
}

/** La suggestion quitte la liste ; `block` : son titre n'est plus jamais suggéré au compte (« Ne plus proposer »). */
export async function dropSuggestion(call: EnrichCall, suggestionId: string, block: boolean): Promise<EnrichOutcome> {
  const opened = await open(call);
  if (!opened) return fail("not_found");
  const { view, playlistId } = opened.draw;
  const dropped = await serialized(view.userId, playlistId, async () => {
    const now = await readEnrich(view.userId, playlistId);
    const target = now?.suggestions.find((s) => s.id === suggestionId);
    if (!now || !target) return null;
    await writeEnrich({ ...now, suggestions: now.suggestions.filter((s) => s.id !== suggestionId) });
    return target;
  });
  if (dropped) {
    if (block) await blockTrack(view.userId, dropped.key, dropped.identity);
    tellEnrich(view.userId, playlistId);
  }
  return stateOf(opened);
}
