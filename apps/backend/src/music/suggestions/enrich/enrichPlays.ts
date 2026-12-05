/**
 * Octave — les ÉCOUTES COMPLÈTES d'un titre suggéré par Enrichir, et le seuil au-delà duquel il se garde hors ligne
 * avec sa playlist. UNE règle, pas deux compteurs pour un même titre :
 * - un titre d'EXTENSION : le compteur que l'extension tient déjà (ses rapports `played`) et SON seuil, son réglage
 *   d'administration — lus par `POST <recommend>/plays` ;
 * - un titre de la BIBLIOTHÈQUE : l'extension ne voit jamais ses écoutes — le cœur compte ici celles que les clients
 *   lui rapportent menées au bout (`POST /api/music/playback`, `stop` + `completed`), sous le même seuil.
 */

import type { JellyfinUser } from "../../../middleware/auth";
import { libraryTrackKey, externalTrackKey } from "../../contract/musicKeys";
import { RECOMMEND_PLAYS_MAX, readRecommendPlays } from "../../contract/musicSuggestions";
import type { ExternalRef } from "../../contract/musicTypes";
import { normalizeId } from "../../jellyfin/musicJellyfin";
import { callerOf, postToGuest, providersFor, type GuestPost } from "../suggestProviders";
import { enabledEnrichOf, readEnrich, serialized, writeEnrich } from "./enrichStore";

const PLAYS_TIMEOUT_MS = 2_500;
const THRESHOLD_TTL_MS = 60_000;

export interface ProviderPlays {
  /** Les écoutes complètes par clé de titre (`ext:…`) — seulement ce qu'un fournisseur a su dire. */
  plays: Map<string, number>;
  /** Le seuil de chaque fournisseur ; `null` : jamais. */
  thresholds: Map<string, number | null>;
  /** Le seuil d'un titre de la bibliothèque : le plus bas des fournisseurs du compte ; `null` : jamais. */
  keepAfterPlays: number | null;
}

const thresholdMemo = new Map<string, { at: number; value: number | null }>();

/**
 * Ce que les fournisseurs du compte disent de ces titres. Sans titre à demander, le seuil d'un fournisseur se relit
 * au plus une fois par minute. Un fournisseur muet : son dernier seuil connu, aucune écoute (les valeurs gardées restent).
 */
export async function providerPlays(user: JellyfinUser, refs: readonly ExternalRef[], post: GuestPost = postToGuest): Promise<ProviderPlays> {
  const out: ProviderPlays = { plays: new Map(), thresholds: new Map(), keepAfterPlays: null };
  for (const provider of await providersFor(user)) {
    const ids = refs.filter((r) => r.pluginId === provider.pluginId).map((r) => r.id).slice(0, RECOMMEND_PLAYS_MAX);
    const known = thresholdMemo.get(provider.pluginId);
    if (ids.length === 0 && known && Date.now() - known.at < THRESHOLD_TTL_MS) {
      out.thresholds.set(provider.pluginId, known.value);
      continue;
    }
    const raw = await post(provider, "/plays", callerOf(user), { ids }, PLAYS_TIMEOUT_MS).catch(() => null);
    if (raw === null) {
      out.thresholds.set(provider.pluginId, known?.value ?? null);
      continue;
    }
    const told = readRecommendPlays(raw);
    thresholdMemo.set(provider.pluginId, { at: Date.now(), value: told.keepAfterPlays });
    out.thresholds.set(provider.pluginId, told.keepAfterPlays);
    for (const id of ids) out.plays.set(externalTrackKey({ pluginId: provider.pluginId, id }), told.plays[id] ?? 0);
  }
  const set = [...out.thresholds.values()].filter((t): t is number => t !== null);
  out.keepAfterPlays = set.length > 0 ? Math.min(...set) : null;
  return out;
}

/**
 * Une écoute MENÉE AU BOUT d'un titre de la bibliothèque : si une playlist enrichie du compte le suggère, elle la
 * compte. Sans suggestion de ce titre : rien n'est lu au-delà des playlists enrichies du compte, rien n'est écrit.
 */
export async function noteCompletedListen(userId: string, itemId: string): Promise<number> {
  const key = libraryTrackKey(normalizeId(itemId));
  let counted = 0;
  for (const candidate of await enabledEnrichOf(userId)) {
    if (!candidate.suggestions.some((s) => s.key === key)) continue;
    await serialized(candidate.userId, candidate.playlistId, async () => {
      const record = await readEnrich(candidate.userId, candidate.playlistId);
      if (!record) return;
      let touched = false;
      for (const suggestion of record.suggestions) {
        if (suggestion.key !== key) continue;
        suggestion.plays += 1;
        touched = true;
      }
      if (touched) {
        await writeEnrich(record);
        counted++;
      }
    });
  }
  return counted;
}

export function resetEnrichPlaysForTests(): void {
  thresholdMemo.clear();
}
