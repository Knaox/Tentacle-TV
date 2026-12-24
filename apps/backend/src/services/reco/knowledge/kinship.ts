import type { Audience } from "./titleKnowledge";
import { citationsOf, knowledgeOf } from "./titleKnowledge";
import { profileOf } from "./tasteVector";
import type { TitleProfile } from "./tasteVector";

/**
 * La PARENTÉ d'un candidat à chaque titre du compte (0..1), telle qu'un bon conseiller
 * la juge : cité parmi les parents du titre aimé (ou l'inverse), des parents en commun,
 * la même promesse et le même ton — à exigence et public comparables. Deux titres
 * peuvent partager trois mots-clés et n'avoir ni le ton ni l'ambition en commun :
 * la ressemblance de contenu (TF-IDF) ne vient ici qu'en appoint.
 */
export interface KinTitle {
  key: string;
  facetKeys: readonly string[];
  rating: number | null;
}

/** Ce que chaque preuve apporte, au mieux (combinées en « ou » : deux preuves valent plus
 *  qu'une). Réglé au banc contre l'étalon (`docs/RECO-MOTEUR.md` § 8). */
export const KINSHIP = {
  /** Cité parmi les parents du titre aimé ; le premier vaut plus que le huitième. */
  cited: 0.9,
  citedRankDecay: 0.08,
  /** L'inverse : le candidat cite le titre aimé. */
  citedBack: 0.6,
  /** Des parents en commun. */
  sharedKin: 0.6,
  sharedKinGain: 1.6,
  /** La même promesse, le même ton. */
  promise: 0.85,
  promiseSharpness: 1,
  /** La ressemblance de contenu (TF-IDF sur genres, mots-clés, auteurs), en appoint. */
  content: 0.25,
  /** La même, quand l'un des deux n'est pas décrit : c'est alors la seule preuve, elle pèse
   *  ce que pèse une promesse — sinon tout un cinéma mal connu du savoir passait derrière. */
  contentAlone: 0.8,
  contentSharpness: 1.2,
  /** Un point d'écart d'exigence retire cette part de la ressemblance. */
  levelStep: 0.1,
  paceGap: 0.85,
};

/** Un titre pour enfants ne ressemble pas à un titre pour adultes avertis, quoi qu'ils racontent. */
const AUDIENCE_ORDER: Record<Audience, number> = { k: 0, f: 1, t: 2, a: 3, x: 3.6 };
export function audienceShare(a: Audience | null, b: Audience | null): number {
  if (!a || !b) return 0.9;
  const gap = Math.abs(AUDIENCE_ORDER[a] - AUDIENCE_ORDER[b]);
  return gap <= 0.7 ? 1 : gap <= 1 ? 0.88 : gap <= 2 ? 0.6 : 0.25;
}

/** Pur : ce que le ton, l'exigence et le public laissent d'une même promesse. */
export function promiseShare(a: TitleProfile, b: TitleProfile): number {
  const level = a.level != null && b.level != null ? Math.max(0.3, 1 - KINSHIP.levelStep * Math.abs(a.level - b.level)) : 0.9;
  const pace = a.pace != null && b.pace != null && Math.abs(a.pace - b.pace) >= 2 ? KINSHIP.paceGap : 1;
  return level * pace * audienceShare(a.audience, b.audience) * a.trust * b.trust;
}

/** Un parent que tout le monde cite rapproche moins que celui que deux titres seuls partagent. */
const kinIdf = (key: string): number => 1 / Math.log(2.7 + citationsOf(key).length);

/** Les parents d'un titre décrit, pondérés (norme 1). Le savoir ne change pas : calculé une fois par titre. */
const kinSets = new Map<string, ReadonlyArray<readonly [string, number]>>();
const NO_KIN: ReadonlyArray<readonly [string, number]> = [];
function kinSetOf(key: string): ReadonlyArray<readonly [string, number]> {
  const k = knowledgeOf(key);
  if (!k) return NO_KIN;
  const known = kinSets.get(key);
  if (known) return known;
  const raw: Array<readonly [string, number]> = [[key, 1.2 * kinIdf(key)]];
  k.kin.forEach((to, rank) => raw.push([to, (1 - 0.05 * rank) * kinIdf(to)]));
  const norm = Math.sqrt(raw.reduce((s, [, v]) => s + v * v, 0));
  const out = raw.map(([to, v]) => [to, v / norm] as const);
  kinSets.set(key, out);
  return out;
}

/** Oublie ce qui a été calculé d'un autre savoir (tests). */
export function resetKinshipCache(): void {
  kinSets.clear();
}

type Posting = Map<string, Array<{ anchor: number; value: number }>>;
function post(map: Posting, key: string, anchor: number, value: number): void {
  const list = map.get(key);
  if (list) list.push({ anchor, value });
  else map.set(key, [{ anchor, value }]);
}

/** Les titres du compte, indexés pour comparer des milliers de candidats sans tout parcourir. */
export class KinshipIndex {
  private readonly profiles: TitleProfile[] = [];
  private readonly keys: string[] = [];
  private readonly byKey = new Map<string, number>();
  private readonly cited: Posting = new Map();
  private readonly shared: Posting = new Map();
  private readonly tags: Posting = new Map();

  add(title: KinTitle): void {
    const i = this.keys.length;
    const profile = profileOf(title.key, title.facetKeys, title.rating);
    this.keys.push(title.key);
    this.byKey.set(title.key, i);
    this.profiles.push(profile);
    knowledgeOf(title.key)?.kin.forEach((to, rank) => post(this.cited, to, i, KINSHIP.cited * (1 - KINSHIP.citedRankDecay * rank)));
    for (const [to, value] of kinSetOf(title.key)) post(this.shared, to, i, value);
    for (const [tag, value] of profile.tags) post(this.tags, tag, i, value);
  }

  /** Parenté du candidat à chaque titre du compte ; `content` : la ressemblance TF-IDF déjà calculée. */
  similarities(candidate: KinTitle, content?: ReadonlyMap<number, number>): Map<number, number> {
    const miss = new Map<number, number>();
    const prove = (anchor: number, strength: number) => miss.set(anchor, (miss.get(anchor) ?? 1) * (1 - Math.min(0.98, Math.max(0, strength))));

    for (const { anchor, value } of this.cited.get(candidate.key) ?? []) prove(anchor, value);
    knowledgeOf(candidate.key)?.kin.forEach((to, rank) => {
      const anchor = this.byKey.get(to);
      if (anchor !== undefined) prove(anchor, KINSHIP.citedBack * (1 - KINSHIP.citedRankDecay * rank));
    });

    const shared = new Map<number, number>();
    for (const [to, value] of kinSetOf(candidate.key)) {
      for (const p of this.shared.get(to) ?? []) shared.set(p.anchor, (shared.get(p.anchor) ?? 0) + value * p.value);
    }
    for (const [anchor, sim] of shared) prove(anchor, KINSHIP.sharedKin * Math.min(1, sim * KINSHIP.sharedKinGain));

    const profile = profileOf(candidate.key, candidate.facetKeys, candidate.rating);
    const promise = new Map<number, number>();
    for (const [tag, value] of profile.tags) {
      for (const p of this.tags.get(tag) ?? []) promise.set(p.anchor, (promise.get(p.anchor) ?? 0) + value * p.value);
    }
    for (const [anchor, sim] of promise) prove(anchor, KINSHIP.promise * Math.pow(sim, KINSHIP.promiseSharpness) * promiseShare(this.profiles[anchor], profile));

    for (const [anchor, sim] of content ?? []) {
      const described = profile.trust >= 1 && this.profiles[anchor].trust >= 1;
      prove(anchor, (described ? KINSHIP.content : KINSHIP.contentAlone) * Math.pow(Math.min(1, sim), KINSHIP.contentSharpness));
    }
    const out = new Map<number, number>();
    for (const [anchor, m] of miss) if (m < 1) out.set(anchor, 1 - m);
    return out;
  }
}
