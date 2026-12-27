/**
 * LA FRAÎCHEUR, appliquée : le moteur décide (`core/…/freshness` : le tableau des lectures, l'évènement qui dit
 * ce qui vient de se périmer), ce fichier retrouve la ligne d'une intention et la compare. Aucune durée, aucune
 * liste d'écrans à relire ne s'écrit ici.
 */
import type { FreshnessRead } from "@tentacle-tv/core/generated/FreshnessRead";
import type { FreshnessSubject } from "@tentacle-tv/core/generated/FreshnessSubject";
import type { FreshnessTable } from "@tentacle-tv/core/generated/FreshnessTable";
import type { AnyIntent } from "./coreKey";

/** Ce qu'il faut d'une lecture : ce que le tableau en dit, ou l'ordinaire. */
export type ReadPolicy = Pick<FreshnessRead, "freshMs" | "about" | "titles" | "launch">;

/** Le tableau, rangé pour s'y retrouver d'un coup. */
export interface FreshnessIndex {
  policyOf(intent: AnyIntent): ReadPolicy;
  /** La lecture que la réponse de ce geste remplace ; `null` : elle n'en remplace aucune. */
  rereadBy(gesture: AnyIntent): AnyIntent | null;
  keepMs: number;
  settledMs: number;
  launchPatienceMs: number;
}

/** Avant que le tableau n'arrive, et pour une lecture qu'il ne nomme pas : la durée ordinaire d'un écran. */
const ORDINARY: ReadPolicy = { freshMs: 30_000, about: [], titles: "no", launch: false };

/** Le moteur n'a pas encore répondu : tout est ordinaire. */
export const NO_TABLE: FreshnessIndex = {
  policyOf: () => ORDINARY, rereadBy: () => null, keepMs: 30 * 60_000, settledMs: 3_000, launchPatienceMs: 2_000,
};

function at(intent: AnyIntent, path: string): string | null {
  let value: unknown = intent;
  for (const step of path.split(".")) value = typeof value === "object" && value !== null ? (value as Record<string, unknown>)[step] : undefined;
  return typeof value === "string" ? value : null;
}

export function indexTable(table: FreshnessTable): FreshnessIndex {
  const reads = new Map(table.reads.map((read) => [read.key, read]));
  const fields = new Map(table.splits.map((split) => [split.key, split.field]));
  const rereads = new Map(table.rereads.map((reread) => [reread.key, reread]));
  const ordinary: ReadPolicy = { ...ORDINARY, freshMs: table.defaultFreshMs };
  return {
    policyOf(intent) {
      const name = `${intent.domain}.${intent.type}`;
      const field = fields.get(name);
      const value = field ? at(intent, field) : null;
      return (value !== null ? reads.get(`${name}:${value}`) : undefined) ?? reads.get(name) ?? reads.get(intent.domain) ?? ordinary;
    },
    rereadBy(gesture) {
      const reread = rereads.get(`${gesture.domain}.${gesture.type}`);
      if (!reread) return null;
      const shared = reread.fields.map((field): [string, unknown] => [field, (gesture as unknown as Record<string, unknown>)[field]]);
      return { domain: gesture.domain, type: reread.read, ...Object.fromEntries(shared) };
    },
    keepMs: table.keepMs,
    settledMs: table.settledMs,
    launchPatienceMs: table.launchPatienceMs,
  };
}

/**
 * Ce qui s'est périmé depuis la dernière relecture : plusieurs annonces du moteur, réunies. Chacune garde son RANG
 * dans l'ordre des choses : une question posée après elle a déjà la réponse d'après.
 */
export interface StaleNews {
  about: Map<FreshnessSubject, number>;
  /** L'état d'un titre a bougé, connu ou non ; 0 : aucun. */
  titlesMoved: number;
  /** Les titres connus. */
  titles: Map<string, number>;
}

export const noNews = (): StaleNews => ({ about: new Map(), titlesMoved: 0, titles: new Map() });

/** Cette réponse montre-t-elle un de ces titres ? Leurs identifiants y sont écrits tels quels. */
export function shows(answer: unknown, titles: ReadonlySet<string>): boolean {
  if (titles.size === 0) return false;
  if (typeof answer === "string") return titles.has(answer);
  if (Array.isArray(answer)) return answer.some((item) => shows(item, titles));
  if (typeof answer !== "object" || answer === null) return false;
  return Object.values(answer).some((value) => shows(value, titles));
}

/** La réponse d'une lecture partie au rang `askedAt` (0 : on ne sait pas) vaut-elle encore, après ces nouvelles ? */
export function perishes(policy: ReadPolicy, answer: unknown, news: StaleNews, askedAt: number): boolean {
  if (policy.about.some((subject) => (news.about.get(subject) ?? 0) > askedAt)) return true;
  if (news.titlesMoved <= askedAt || policy.titles === "no") return false;
  return policy.titles === "any" || shows(answer, new Set([...news.titles].flatMap(([id, at]) => (at > askedAt ? [id] : []))));
}
