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
export type ReadPolicy = Pick<FreshnessRead, "freshMs" | "about" | "titles" | "launch" | "named">;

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
const ORDINARY: ReadPolicy = { freshMs: 30_000, about: [], titles: "no", launch: false, named: null };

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
  /** Un sujet périmé en entier. */
  about: Map<FreshnessSubject, number>;
  /** Un sujet périmé pour ce qu'il nomme seulement (une playlist, une liste). */
  named: Map<FreshnessSubject, Map<string, number>>;
  /** L'état d'un titre a bougé, connu ou non ; 0 : aucun. */
  titlesMoved: number;
  /** Les titres connus. */
  titles: Map<string, number>;
}

export const noNews = (): StaleNews => ({ about: new Map(), named: new Map(), titlesMoved: 0, titles: new Map() });

/** Range une annonce du moteur parmi les nouvelles, à son rang. */
export function tellNews(news: StaleNews, event: { about: readonly FreshnessSubject[]; titles: readonly string[] | null; names: readonly string[] | null }, rank: number): void {
  for (const subject of event.about) {
    if (!event.names) {
      news.about.set(subject, rank);
      continue;
    }
    const names = news.named.get(subject) ?? new Map<string, number>();
    for (const name of event.names) names.set(name, rank);
    news.named.set(subject, names);
  }
  if (event.titles) {
    news.titlesMoved = rank;
    for (const id of event.titles) news.titles.set(id, rank);
  }
}

/** Une liste se nomme « playlist:<id> » ; le moteur parle parfois de la même playlist par son seul identifiant. */
const LIST = "playlist:";

/** Le dernier rang où ce sujet s'est périmé pour cette question : tout entier, ou pour ce qu'elle nomme. */
function perishedAt(policy: ReadPolicy, intent: AnyIntent | null, subject: FreshnessSubject, news: StaleNews): number {
  const whole = news.about.get(subject) ?? 0;
  const names = news.named.get(subject);
  if (!names) return whole;
  const mine = policy.named && intent ? at(intent, policy.named) : null;
  // Une lecture qui ne nomme rien (la liste des playlists) parle de toutes.
  if (mine === null) return Math.max(whole, ...names.values());
  const bare = mine.startsWith(LIST) ? names.get(mine.slice(LIST.length)) : undefined;
  return Math.max(whole, names.get(mine) ?? 0, bare ?? 0);
}

/** Cette réponse montre-t-elle un de ces titres ? Leurs identifiants y sont écrits tels quels. */
export function shows(answer: unknown, titles: ReadonlySet<string>): boolean {
  if (titles.size === 0) return false;
  if (typeof answer === "string") return titles.has(answer);
  if (Array.isArray(answer)) return answer.some((item) => shows(item, titles));
  if (typeof answer !== "object" || answer === null) return false;
  return Object.values(answer).some((value) => shows(value, titles));
}

/** La réponse d'une lecture partie au rang `askedAt` (0 : on ne sait pas) vaut-elle encore, après ces nouvelles ? */
export function perishes(policy: ReadPolicy, answer: unknown, news: StaleNews, askedAt: number, intent: AnyIntent | null = null): boolean {
  if (policy.about.some((subject) => perishedAt(policy, intent, subject, news) > askedAt)) return true;
  if (news.titlesMoved <= askedAt || policy.titles === "no") return false;
  return policy.titles === "any" || shows(answer, new Set([...news.titles].flatMap(([id, at]) => (at > askedAt ? [id] : []))));
}
