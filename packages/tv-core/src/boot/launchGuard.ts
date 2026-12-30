/**
 * LE LANCEMENT SOBRE : une app qui tombe à son arrivée se répare d'elle-même.
 *
 * Le 30/12/2026, sur une Apple TV 4K, l'arrivée sur l'accueil faisait tomber le serveur de rendu de tvOS, donc l'app, à
 * chaque lancement : plus aucun moyen d'y entrer. Chaque lancement laisse donc une NOTE sur l'appareil — où il en est —,
 * effacée une fois la page vivante depuis un moment, ou l'app quittée normalement. Une note encore là au lancement
 * suivant : le précédent est tombé, et celui-ci se passe de ce qui coûte au rendu (l'ouverture animée, la dérive de
 * l'image, la bande-annonce derrière la scène, les fondus plein écran). Rien ne s'affiche : l'app marche.
 *
 * Le suivant redevient normal ; s'il retombe, la version entière reste sobre — jamais un coup sur deux. Une nouvelle
 * version a de nouveau sa chance. L'étape atteinte et le compte des chutes restent lisibles dans le stockage.
 *
 * Module pur : la note se lit, s'écrit et se date chez l'appelant.
 */

/** La clé du stockage : à l'APPAREIL, jamais au compte ni au profil (aucun déjumelage ne l'efface). */
export const LAUNCH_GUARD_KEY = "tentacle_launch_guard";

/** Une page vivante depuis ce temps : le lancement est réussi. */
export const LAUNCH_SETTLED_MS = 10_000;

/** Tant de chutes sans un lancement normal réussi : la version reste sobre. */
export const LAUNCH_FAILURES_MAX = 2;

/** Où en est un lancement : l'ouverture, la première page posée dessous, la page seule à l'écran. */
export type LaunchStage = "opening" | "firstPage" | "alive";
const STAGES: readonly LaunchStage[] = ["opening", "firstPage", "alive"];

export interface LaunchFailure {
  build: string;
  stage: LaunchStage;
  sober: boolean;
  startedAt: number;
}

export interface LaunchRecord {
  /** La version installée (son numéro, et ce qui distingue deux installations du même numéro). */
  build: string;
  /** L'étape du lancement en cours ; `null` : le dernier s'est bien passé. */
  running: LaunchStage | null;
  sober: boolean;
  startedAt: number;
  /** Les chutes de cette version depuis son dernier lancement normal réussi. */
  failures: number;
  /** Pour le diagnostic : toutes les chutes, et la dernière. */
  totalFailures: number;
  lastFailure: LaunchFailure | null;
}

/** Un lancement commence : la note à écrire AVANT de rien dessiner ; `sober` y dit comment il se passe. */
export function beginLaunch(previous: LaunchRecord | null, build: string, now: number): LaunchRecord {
  const fell = previous !== null && previous.running !== null;
  const same = previous?.build === build;
  const failures = same ? previous.failures + (fell ? 1 : 0) : 0;
  return {
    build,
    running: "opening",
    sober: same && (fell || failures >= LAUNCH_FAILURES_MAX),
    startedAt: now,
    failures,
    totalFailures: (previous?.totalFailures ?? 0) + (fell ? 1 : 0),
    lastFailure: fell && previous.running !== null
      ? { build: previous.build, stage: previous.running, sober: previous.sober, startedAt: previous.startedAt }
      : previous?.lastFailure ?? null,
  };
}

/** Une étape de plus : le même objet si rien ne change (rien à réécrire), jamais en arrière. */
export function reachStage(record: LaunchRecord, stage: LaunchStage): LaunchRecord {
  if (record.running === null || STAGES.indexOf(stage) <= STAGES.indexOf(record.running)) return record;
  return { ...record, running: stage };
}

/** Le lancement est réussi. Normal, il efface les chutes d'avant ; sobre, il ne prouve rien pour le suivant. */
export function endLaunch(record: LaunchRecord): LaunchRecord {
  if (record.running === null) return record;
  return { ...record, running: null, failures: record.sober ? record.failures : 0 };
}

const isStage = (value: unknown): value is LaunchStage => STAGES.includes(value as LaunchStage);
const count = (value: unknown): number => (typeof value === "number" && Number.isFinite(value) && value > 0 ? Math.floor(value) : 0);

/** La note relue ; illisible ou d'un autre format : comme si elle n'existait pas. */
export function parseLaunchRecord(raw: string | null): LaunchRecord | null {
  if (!raw) return null;
  let value: unknown;
  try {
    value = JSON.parse(raw);
  } catch {
    return null;
  }
  if (typeof value !== "object" || value === null) return null;
  const v = value as Partial<LaunchRecord>;
  if (typeof v.build !== "string" || !(v.running === null || isStage(v.running))) return null;
  const last = v.lastFailure;
  return {
    build: v.build,
    running: v.running,
    sober: v.sober === true,
    startedAt: count(v.startedAt),
    failures: count(v.failures),
    totalFailures: count(v.totalFailures),
    lastFailure: last && typeof last.build === "string" && isStage(last.stage)
      ? { build: last.build, stage: last.stage, sober: last.sober === true, startedAt: count(last.startedAt) }
      : null,
  };
}
