/**
 * Octave — la SUGGESTION de titres (capacités `music.suggestions` et `music.enrich`, contrat `musicSuggestions.ts`) :
 * des graines, des exclusions, un nombre → des titres LISIBLES pour ce compte. La bibliothèque selon ses goûts
 * (`suggestLibrary.ts`), mêlée à ce que les extensions « fournisseur de suggestions » proposent hors bibliothèque
 * (`suggestExternal.ts`). Jamais un titre de la file, de la playlist nommée, ni un titre que le compte a refusé.
 */

import type { JellyfinUser } from "../../middleware/auth";
import { libraryTrackKey, parseTrackKey } from "../contract/musicKeys";
import type { ExternalRecommendRequest, MusicSuggestionsResponse } from "../contract/musicSuggestions";
import { rowsByIds } from "../index/indexQueries";
import type { IndexRow } from "../index/indexTypes";
import { normalizeId } from "../jellyfin/musicJellyfin";
import { playlistAccess } from "../playlistMembers/playlistAccess";
import { playlistEntries } from "../playlists/playlistJellyfin";
import { tracksOf, visibleRows, type UserView } from "../view/viewContext";
import { blockedFor } from "./blockStore";
import { externalSuggestions, type ExternalPicks, type SeedRef } from "./suggestExternal";
import { libraryCandidate, libraryCandidates } from "./suggestLibrary";
import { identityParts } from "./suggestQueries";
import { drawCandidates, mergeCandidates, mixSources, trackIdentity, WEIGHTS, type Exclusions } from "./suggestRules";

export interface SuggestAsk {
  view: UserView;
  /** Le compte de la requête : les extensions sont appelées en son nom. `null` : la bibliothèque seule. */
  user: JellyfinUser | null;
  purpose: ExternalRecommendRequest["purpose"];
  /** Les clés des graines, les plus récentes en dernier. */
  seeds: readonly string[];
  /** Les clés à ne jamais rendre. */
  exclude: readonly string[];
  count: number;
  /** La playlist dont tous les titres sont écartés. */
  playlistId: string | null;
  /** Des identités (titre + artiste) à écarter en plus : des titres hors bibliothèque que l'appelant connaît. */
  excludeIdentities?: readonly string[];
  random?: () => number;
  /** Les tests : ce que rendent les fournisseurs. */
  external?: (ask: Parameters<typeof externalSuggestions>[0]) => Promise<ExternalPicks>;
}

/** Les titres d'une playlist (identifiants), lus au nom de qui la voit ; aucun si elle ne se lit pas. */
async function playlistItemIds(userId: string, playlistId: string): Promise<string[]> {
  const access = await playlistAccess(userId, playlistId).catch(() => null);
  if (!access) return [];
  return ((await playlistEntries(access.readerId, playlistId).catch(() => null)) ?? []).map((e) => e.itemId);
}

function libraryId(key: string): string | null {
  const parsed = parseTrackKey(key);
  return parsed?.kind === "library" ? normalizeId(parsed.jellyfinId) : null;
}

/** Les graines, dans leur ordre : les lignes VISIBLES de la bibliothèque et les références d'extension. */
function seedRefs(seeds: readonly string[], rows: ReadonlyMap<string, IndexRow>, view: UserView): SeedRef[] {
  const out: SeedRef[] = [];
  for (const key of seeds) {
    const parsed = parseTrackKey(key);
    if (parsed?.kind === "external") out.push({ kind: "external", ref: parsed.ref });
    if (parsed?.kind !== "library") continue;
    const row = rows.get(normalizeId(parsed.jellyfinId));
    if (row && row.kind === "track" && visibleRows(view, [row]).length > 0) out.push({ kind: "library", row });
  }
  return out;
}

export async function suggestTracks(ask: SuggestAsk): Promise<MusicSuggestionsResponse> {
  const { view, count } = ask;
  if (view.access.mode === "none" || count <= 0) return { tracks: [], library: 0, external: 0 };

  const [playlistIds, blocked] = await Promise.all([
    ask.playlistId ? playlistItemIds(view.userId, ask.playlistId) : Promise.resolve([]),
    blockedFor(view.userId),
  ]);
  // Tout ce qui est écarté, par clé — la file, la playlist, les refus du compte — et par identité (titre + artiste).
  const excludedIds = new Set<string>(playlistIds);
  const keys = new Set<string>([...ask.exclude, ...ask.seeds, ...blocked.keys]);
  for (const key of [...ask.exclude, ...ask.seeds]) {
    const id = libraryId(key);
    if (id) excludedIds.add(id);
  }
  for (const id of excludedIds) keys.add(libraryTrackKey(id));
  const seedIds = ask.seeds.map(libraryId).filter((id): id is string => id !== null);
  const [parts, rows] = await Promise.all([identityParts([...excludedIds]), rowsByIds(seedIds)]);
  const identities = new Set<string>([...blocked.identities, ...(ask.excludeIdentities ?? [])]);
  for (const part of parts) identities.add(trackIdentity(part.name, part.artist));
  const exclusions: Exclusions = { keys, identities };

  const seeds = seedRefs(ask.seeds, rows, view);
  const seedRows = seeds.flatMap((s) => (s.kind === "library" ? [s.row] : []));
  const askExternal = ask.external ?? externalSuggestions;
  const user = ask.user;
  const [candidates, external] = await Promise.all([
    libraryCandidates(view, seedRows),
    user ? askExternal({ view, user, purpose: ask.purpose, seeds, exclusions, count }).catch(() => ({ tracks: [], inLibrary: [] })) : Promise.resolve({ tracks: [], inLibrary: [] }),
  ]);
  // Ce qu'un fournisseur recommande et que la bibliothèque a : un bon candidat pour elle.
  const withPicks = mergeCandidates([candidates, external.inLibrary.filter((r) => r.kind === "track").map((r) => libraryCandidate(r, WEIGHTS.seedGenre))]);
  const picked = drawCandidates(withPicks, count, exclusions, ask.random).map((c) => c.item);
  const libraryTracks = await tracksOf(view, picked);
  const pickedIdentities = new Set(picked.map((r) => trackIdentity(r.name, r.artists[0]?.name ?? r.albumArtist)));
  const externalTracks = external.tracks.filter((t) => !pickedIdentities.has(trackIdentity(t.title, t.artists[0]?.name)));
  const tracks = mixSources(libraryTracks, externalTracks, count);
  const fromExternal = tracks.filter((t) => t.external !== null).length;
  return { tracks, library: tracks.length - fromExternal, external: fromExternal };
}
