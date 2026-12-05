/**
 * Octave — « Ne plus proposer » (`music_suggestion_blocks`) : les titres qu'un compte ne veut plus voir suggérés,
 * ni par Enrichir ni par la lecture continue. Gardés par clé ET par identité (titre + artiste) : le même titre
 * sous une autre clé ne revient pas. Une base qui ne répond pas : rien n'est bloqué, la suggestion continue.
 */

import { getPrisma } from "../../services/db";
import { normalizeId } from "../jellyfin/musicJellyfin";
import type { Exclusions } from "./suggestRules";

/** Au plus par compte ; au-delà, les plus anciens blocages s'effacent. */
const BLOCKS_MAX = 2_000;

export async function blockedFor(userId: string): Promise<Exclusions> {
  try {
    const rows = await getPrisma().musicSuggestionBlock.findMany({ where: { userId: normalizeId(userId) }, select: { trackKey: true, identity: true } });
    return { keys: new Set(rows.map((r) => r.trackKey)), identities: new Set(rows.map((r) => r.identity).filter((i) => i.length > 1)) };
  } catch (error) {
    console.warn("[music] blocages de suggestions illisibles :", (error as Error).message);
    return { keys: new Set(), identities: new Set() };
  }
}

export async function blockTrack(userId: string, trackKey: string, identity: string): Promise<void> {
  const id = normalizeId(userId);
  const prisma = getPrisma();
  await prisma.musicSuggestionBlock.upsert({
    where: { userId_trackKey: { userId: id, trackKey } },
    create: { userId: id, trackKey, identity },
    update: { identity },
  });
  const count = await prisma.musicSuggestionBlock.count({ where: { userId: id } });
  if (count <= BLOCKS_MAX) return;
  const oldest = await prisma.musicSuggestionBlock.findMany({ where: { userId: id }, orderBy: { createdAt: "asc" }, take: count - BLOCKS_MAX, select: { trackKey: true } });
  await prisma.musicSuggestionBlock.deleteMany({ where: { userId: id, trackKey: { in: oldest.map((r) => r.trackKey) } } });
}
