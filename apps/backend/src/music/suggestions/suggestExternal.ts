/**
 * Octave — ce que les FOURNISSEURS de suggestions (extensions, `suggestProviders.ts`) proposent pour une demande :
 * leurs titres hors bibliothèque, validés (`readRecommendedTracks`), débarrassés des exclusions et de ce que la
 * bibliothèque du compte a déjà (la règle de `POST /api/music/match`) — ces derniers deviennent des candidats de
 * plus pour la bibliothèque. Un fournisseur lent ou muet ne retarde pas la réponse au-delà de `PROVIDER_TIMEOUT_MS`.
 */

import type { JellyfinUser } from "../../middleware/auth";
import type { MusicMatchTrackQuery } from "../contract/musicCoreApi";
import { RECOMMEND_COUNT_MAX, RECOMMEND_EXCLUDE_MAX, RECOMMEND_SEEDS_MAX, readRecommendedTracks, type ExternalRecommendRequest, type ExternalRecommendSeed } from "../contract/musicSuggestions";
import { parseTrackKey } from "../contract/musicKeys";
import type { ExternalRef, MusicTrack } from "../contract/musicTypes";
import type { IndexRow } from "../index/indexTypes";
import { matchTracks } from "../view/matchViews";
import type { UserView } from "../view/viewContext";
import { callerOf, postToGuest, providersFor, type GuestPost, type SuggestionProvider } from "./suggestProviders";
import { trackIdentity, type Exclusions } from "./suggestRules";

export const PROVIDER_TIMEOUT_MS = 4_000;

/** Une graine, dans l'ordre de la file : un titre de la bibliothèque, ou un titre d'une extension. */
export type SeedRef = { kind: "library"; row: IndexRow } | { kind: "external"; ref: ExternalRef };

export interface ExternalAsk {
  view: UserView;
  user: JellyfinUser;
  purpose: ExternalRecommendRequest["purpose"];
  seeds: readonly SeedRef[];
  exclusions: Exclusions;
  /** Combien de titres le cœur veut au final (il en demande plus au fournisseur). */
  count: number;
}

export interface ExternalPicks {
  /** Les titres hors bibliothèque retenus, les meilleurs d'abord. */
  tracks: MusicTrack[];
  /** Ce qu'un fournisseur recommande et que la bibliothèque a : à proposer par elle. */
  inLibrary: IndexRow[];
}

const NOTHING: ExternalPicks = { tracks: [], inLibrary: [] };

/** Les graines décrites à CE fournisseur : la bibliothèque par ses noms et MBID, ses propres titres par leur identifiant. */
export function seedsFor(pluginId: string, seeds: readonly SeedRef[]): ExternalRecommendSeed[] {
  const out: ExternalRecommendSeed[] = [];
  for (const seed of seeds) {
    if (seed.kind === "library") {
      const row = seed.row;
      out.push({
        externalId: null,
        title: row.name,
        artists: row.artists.map((a) => ({ name: a.name, mbid: a.mbid })),
        albumTitle: row.albumName,
        durationMs: row.durationMs,
        recording: row.recordingMbid,
      });
    } else if (seed.ref.pluginId === pluginId) {
      // Le cœur ne sait rien d'un titre d'extension : son identifiant suffit à qui l'a donné.
      out.push({ externalId: seed.ref.id, title: "", artists: [], albumTitle: null, durationMs: null, recording: null });
    }
  }
  return out.slice(-RECOMMEND_SEEDS_MAX);
}

/** Les identifiants de CE fournisseur parmi les clés exclues. */
function excludedIdsFor(pluginId: string, keys: ReadonlySet<string>): string[] {
  const ids: string[] = [];
  for (const key of keys) {
    const parsed = parseTrackKey(key);
    if (parsed?.kind === "external" && parsed.ref.pluginId === pluginId) ids.push(parsed.ref.id);
  }
  return ids.slice(-RECOMMEND_EXCLUDE_MAX);
}

async function askProvider(provider: SuggestionProvider, ask: ExternalAsk, post: GuestPost): Promise<MusicTrack[]> {
  const body: ExternalRecommendRequest = {
    purpose: ask.purpose,
    seeds: seedsFor(provider.pluginId, ask.seeds),
    exclude: excludedIdsFor(provider.pluginId, ask.exclusions.keys),
    count: Math.min(RECOMMEND_COUNT_MAX, ask.count * 3 + 5),
  };
  const raw = await post(provider, "", callerOf(ask.user), body, PROVIDER_TIMEOUT_MS).catch(() => null);
  return raw === null ? [] : readRecommendedTracks(raw, provider.pluginId);
}

/** Chaque fournisseur à son tour, un titre à la fois : aucun ne prend tout le lot. */
function interleave(lists: readonly MusicTrack[][]): MusicTrack[] {
  const out: MusicTrack[] = [];
  const longest = Math.max(0, ...lists.map((l) => l.length));
  for (let i = 0; i < longest; i++) for (const list of lists) if (list[i]) out.push(list[i] as MusicTrack);
  return out;
}

/** Un titre d'extension, tel que la règle de `POST /api/music/match` le cherche dans la bibliothèque (`ref` = sa clé). */
export function matchQuery(track: MusicTrack): MusicMatchTrackQuery {
  return {
    ref: track.key,
    title: track.title,
    artists: track.artists.map((a) => ({ name: a.name, mbid: a.mbid ?? null })),
    albumTitle: track.album?.title ?? null,
    durationMs: track.durationMs ?? null,
    recording: track.mbids?.recording ?? null,
  };
}

export async function externalSuggestions(ask: ExternalAsk, post: GuestPost = postToGuest): Promise<ExternalPicks> {
  const providers = await providersFor(ask.user);
  if (providers.length === 0) return NOTHING;
  const lists = await Promise.all(providers.map((provider) => askProvider(provider, ask, post)));
  const seen = new Set<string>();
  const kept: MusicTrack[] = [];
  for (const track of interleave(lists)) {
    const identity = trackIdentity(track.title, track.artists[0]?.name);
    if (ask.exclusions.keys.has(track.key) || ask.exclusions.identities.has(identity) || seen.has(identity)) continue;
    seen.add(identity);
    kept.push(track);
  }
  if (kept.length === 0) return NOTHING;
  // Ce que la bibliothèque a déjà ne se propose pas « hors bibliothèque » : elle le proposera elle-même.
  const owned = await matchTracks(ask.view, kept.map(matchQuery)).catch(() => new Map<string, IndexRow>());
  return { tracks: kept.filter((t) => !owned.has(t.key)), inLibrary: [...new Map([...owned.values()].map((r) => [r.id, r])).values()] };
}
