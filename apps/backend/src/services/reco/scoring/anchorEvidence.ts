import type { IndexedAnchor } from "./tasteIndex";
import { refusalShare } from "./tasteTerms";
import type { RefusalTraits } from "./tasteTerms";

/**
 * Ce que les titres d'un compte disent d'un candidat : les plus proches de ceux qu'il aime
 * portent, les plus proches de ceux qu'il refuse éloignent. Pur — la même lecture sert au
 * classement et au parcours du catalogue décrit (candidates/knowledgeSource).
 */
export interface AnchorEvidence {
  positive: number;
  negative: number;
  /** Les titres aimés qui portent, du plus fort au moins fort. */
  top: Array<{ anchor: number; contribution: number; similarity: number }>;
}

/** Écart de parenté sur lequel un refus passe de « rien » à « entier » face au titre aimé le plus proche. */
const CONTRAST_SPAN = 0.3;

/**
 * Pur : la part d'un refus qui vaut quand un titre AIMÉ ressemble au candidat autant ou plus
 * que le titre refusé. Qui adore trois shōnens courts et refuse deux feuilletons ne refuse pas
 * le shōnen : à parenté égale le refus compte à moitié, et plus du tout si l'aimé est
 * nettement plus proche.
 */
export function contrastShare(refusedKin: number, lovedKin: number): number {
  return Math.min(1, Math.max(0, 0.5 + (refusedKin - lovedKin) / CONTRAST_SPAN));
}

export function anchorEvidence(
  anchors: readonly IndexedAnchor[],
  similarities: ReadonlyMap<number, number>,
  candidateKey: string,
  traits: RefusalTraits,
  opts: { neighbors: number; sharpness: number }
): AnchorEvidence {
  const top: AnchorEvidence["top"] = [];
  const refused: Array<{ anchor: number; similarity: number }> = [];
  let closest = 0;
  for (const [i, sim] of similarities) {
    // Le titre lui-même (dans Ma liste, par exemple) ne se recommande pas.
    if (anchors[i].key === candidateKey || !(sim > 0)) continue;
    const similarity = Math.min(1, sim);
    if (anchors[i].weight > 0) {
      closest = Math.max(closest, similarity);
      top.push({ anchor: i, similarity, contribution: Math.pow(similarity, opts.sharpness) * anchors[i].weight });
    } else refused.push({ anchor: i, similarity });
  }
  top.sort((a, b) => b.contribution - a.contribution);
  top.length = Math.min(top.length, opts.neighbors);
  const negatives = refused
    .map(({ anchor, similarity }) => {
      const a = anchors[anchor];
      // Un refus pèse par ce qui l'EXPLIQUE (format, époque, saga), pas par le seul genre.
      const explained = a.traits ? refusalShare(a.traits, traits) : 1;
      return Math.pow(similarity, opts.sharpness) * -a.weight * explained * contrastShare(similarity, closest);
    })
    .sort((a, b) => b - a)
    .slice(0, opts.neighbors);
  return {
    top,
    positive: top.reduce((s, t) => s + t.contribution, 0),
    negative: negatives.reduce((s, v) => s + v, 0),
  };
}
