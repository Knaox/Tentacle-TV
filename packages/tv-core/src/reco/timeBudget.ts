import { tvDuration } from "../titles/facts";

/**
 * « COMBIEN DE TEMPS AVEZ-VOUS ? » (« Mue TV », « Pour vous ») : on règle le
 * temps de sa soirée, et seuls les titres qui tiennent dedans restent allumés —
 * un film entier, ce qui RESTE d'un film commencé, l'épisode suivant d'une série.
 *
 * Les règles sont celles du moteur (`core/…/discovery/time_budget`), que le
 * bureau et le mobile emploient : mêmes crans, mêmes sources, même ordre, même
 * clé de stockage. Le téléviseur n'embarque pas le moteur : elles sont redites
 * ici, avec les mêmes cas d'essai. Rien n'est envoyé, le temps choisi reste sur
 * l'appareil.
 *
 * Module pur : l'intégration lit les listes, déjà en cache pour la plupart.
 */

/** La clé de stockage (la même que le bureau et le mobile : ne jamais la renommer). */
export const TIME_BUDGET_STORAGE_KEY = "tentacle_reco_time_budget";
/** Une heure quarante : un film ordinaire. */
export const TIME_BUDGET_USUAL = 100;
/** Le bout de la glissière : ce temps, ou n'importe lequel au-delà. */
export const TIME_BUDGET_TOP = 230;
/** En deçà de tant de titres, la bibliothèque complète. */
export const TIME_BUDGET_ENOUGH = 14;
/** À partir de ce temps, les plus longs films se demandent. */
export const TIME_BUDGET_NEAR_END = 165;
/** Les titres montrés au plus, hors films fleuves. */
export const TIME_BUDGET_MOST = 36;
const LONG = 150;
const LONG_MOST = 18;

/** `[jusqu'à, de combien]` : fins pour les épisodes, plus larges pour les films. */
const STEPS: ReadonlyArray<readonly [number, number]> = [[60, 5], [150, 10], [210, 15], [TIME_BUDGET_TOP, 20]];

function buildStops(): number[] {
  const stops: number[] = [];
  let at = 0;
  for (const [until, step] of STEPS) while (at < until) stops.push((at += step));
  return stops;
}

/** Tous les temps que la glissière sait dire, en minutes. */
export const TIME_BUDGET_STOPS: readonly number[] = buildStops();

/** Le cran le plus proche d'un temps. */
export function timeBudgetStopOf(minutes: number): number {
  let best = 0;
  TIME_BUDGET_STOPS.forEach((stop, i) => {
    if (Math.abs(stop - minutes) < Math.abs(TIME_BUDGET_STOPS[best] - minutes)) best = i;
  });
  return best;
}

/** Le cran du temps gardé sur l'appareil ; illisible ou absent : une heure quarante. */
export function timeBudgetKept(raw: string | null | undefined): number {
  const kept = raw ? Number(raw) : Number.NaN;
  return timeBudgetStopOf(Number.isFinite(kept) ? kept : TIME_BUDGET_USUAL);
}

/** Au bout, tout tient. */
export const timeBudgetEndless = (minutes: number): boolean => minutes >= TIME_BUDGET_TOP;

/** La part de la barre remplie : 1 h 40 en font 43 % (artefact, `LR.time`). */
export const timeBudgetShare = (minutes: number): number => Math.min(1, minutes / TIME_BUDGET_TOP);

/** D'où vient un titre, du plus attendu au moins : quand la place manque, les derniers cèdent. */
export const TIME_BUDGET_SOURCES = ["resume", "nextUp", "reco", "watchlist", "library"] as const;
export type TimeBudgetSource = (typeof TIME_BUDGET_SOURCES)[number];

export interface TimeBudgetPick<T> {
  id: string;
  minutes: number;
  /** Ce temps est ce qui RESTE d'un titre commencé. */
  started: boolean;
  source: TimeBudgetSource;
  item: T;
}

/** Ce que la règle lit d'un titre de Jellyfin. */
export interface TimeBudgetItemLike {
  Id: string;
  Type: string;
  Name?: string | null;
  SeriesName?: string | null;
  RunTimeTicks?: number | null;
  UserData?: { PlaybackPositionTicks?: number; Played?: boolean } | null;
}

const TICKS_PER_MINUTE = 60 * 10_000_000;

/** Un titre et le temps qu'il prend ; `null` : une série entière, un titre déjà vu, une durée inconnue. */
export function timeBudgetPickOf<T extends TimeBudgetItemLike>(item: T, source: TimeBudgetSource): TimeBudgetPick<T> | null {
  if (item.Type !== "Movie" && item.Type !== "Episode") return null;
  const total = item.RunTimeTicks ?? 0;
  if (total <= 0) return null;
  const at = item.UserData?.PlaybackPositionTicks ?? 0;
  const started = at > 0 && at < total;
  if (!started && item.UserData?.Played) return null;
  const minutes = Math.max(1, Math.round((total - (started ? at : 0)) / TICKS_PER_MINUTE));
  return { id: item.Id, minutes, started, source, item };
}

const rankOf = (source: TimeBudgetSource): number => TIME_BUDGET_SOURCES.indexOf(source);
const nameOf = (item: TimeBudgetItemLike): string => (item.Type === "Episode" ? item.SeriesName : item.Name) ?? item.Name ?? "";

/** Du plus court au plus long ; à temps égal, le plus attendu, puis le nom. */
function byLength<T extends TimeBudgetItemLike>(a: TimeBudgetPick<T>, b: TimeBudgetPick<T>): number {
  return a.minutes - b.minutes || rankOf(a.source) - rankOf(b.source) || nameOf(a.item).localeCompare(nameOf(b.item)) || a.id.localeCompare(b.id);
}

export type TimeBudgetLists<T> = Partial<Record<TimeBudgetSource, readonly T[]>> & {
  /** Les plus longs films, demandés quand la main approche du bout. */
  long?: readonly T[];
};

/**
 * Les titres à montrer, du plus court au plus long : un seul par identifiant (le
 * plus attendu l'emporte), `TIME_BUDGET_MOST` au plus ; les films fleuves
 * s'ajoutent à la suite, sans rien chasser.
 */
export function timeBudgetPicks<T extends TimeBudgetItemLike>(lists: TimeBudgetLists<T>): TimeBudgetPick<T>[] {
  const all = TIME_BUDGET_SOURCES.flatMap((source) => (lists[source] ?? []).flatMap((item) => timeBudgetPickOf(item, source) ?? []));
  const kept = new Map<string, TimeBudgetPick<T>>();
  for (const pick of all) if (kept.size < TIME_BUDGET_MOST && !kept.has(pick.id)) kept.set(pick.id, pick);
  const long = [...all, ...(lists.long ?? []).flatMap((item) => timeBudgetPickOf(item, "library") ?? [])];
  let room = LONG_MOST;
  for (const pick of long) {
    if (room === 0) break;
    if (pick.minutes < LONG || kept.has(pick.id)) continue;
    kept.set(pick.id, pick);
    room -= 1;
  }
  return [...kept.values()].sort(byLength);
}

/** Combien tiennent dans ce temps : les premiers de la liste. Au bout, tous. */
export function timeBudgetFits(picks: readonly { minutes: number }[], minutes: number): number {
  return timeBudgetEndless(minutes) ? picks.length : picks.filter((pick) => pick.minutes <= minutes).length;
}

/** L'heure où un titre lancé à `now` (minutes depuis minuit) finirait, sans zéro devant : « 6 h 29 ». */
export function timeBudgetEnd(now: number, minutes: number): string {
  const at = (((now + minutes) % 1440) + 1440) % 1440;
  return `${Math.floor(at / 60)} h ${String(at % 60).padStart(2, "0")}`;
}

/** Le temps choisi, écrit : « 1 h 40 ». */
export const timeBudgetText = (minutes: number): string => tvDuration(minutes);

/**
 * Où la rangée des affiches se pose quand le temps change : rien ne bouge tant
 * que les titres allumés tiennent à l'écran (`visible`) ; au-delà, le dernier
 * allumé y reste. Rend l'indice de la première affiche montrée.
 */
export function timeBudgetFirstShown(fits: number, total: number, visible: number): number {
  return Math.max(0, Math.min(fits, total) - visible);
}
