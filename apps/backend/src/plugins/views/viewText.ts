/**
 * Les briques de LECTURE du contrat des vues : une extension est un tiers,
 * rien de ce qu'elle sert n'est cru. Un texte est nu, rogné et borné ; une clé,
 * un identifiant, une icône, un ton appartiennent à leur liste ou n'existent
 * pas. Pendant Rust : `core/crates/tentacle-core/src/extensions/views/read.rs`,
 * à l'identique (parité).
 *
 * MIROIR (cf. `viewContract.ts`) : aucun import hors de ce dossier.
 */

import { VIEW_ICONS, type ViewActionTone, type ViewBadge, type ViewIcon, type ViewProgress, type ViewTone } from "./viewContract";

export type Json = Record<string, unknown>;

export const isRecord = (value: unknown): value is Json =>
  typeof value === "object" && value !== null && !Array.isArray(value);

/** Les blancs de JavaScript (`\s`, ce que `trim` retire). */
const BLANK = /\s/;
/** Un caractère de contrôle : C0, DEL, C1. */
const isControl = (code: number): boolean => code < 0x20 || code === 0x7f || (code >= 0x80 && code <= 0x9f);

/** Les `max` premières unités UTF-16, sans couper un caractère hors du plan de base. */
export function sliceUnits(text: string, max: number): string {
  if (text.length <= max) return text;
  const code = text.charCodeAt(max - 1);
  return text.slice(0, code >= 0xd800 && code <= 0xdbff ? max - 1 : max);
}

/**
 * Une ligne de texte : chaque blanc ou caractère de contrôle devient une
 * espace, les espaces se resserrent, les bords sont rognés ; vide → rien.
 */
export function readLine(value: unknown, max: number): string | null {
  if (typeof value !== "string") return null;
  let out = "";
  let space = false;
  for (const character of value) {
    if (BLANK.test(character) || isControl(character.charCodeAt(0))) {
      space = true;
    } else {
      if (space && out) out += " ";
      out += character;
      space = false;
    }
  }
  return out ? sliceUnits(out, max) : null;
}

/** Un texte en paragraphes : les sauts de ligne restent, tout autre contrôle devient une espace. */
export function readParagraphs(value: unknown, max: number): string | null {
  if (typeof value !== "string") return null;
  let out = "";
  for (const character of value.replace(/\r\n?/g, "\n")) {
    const code = character.charCodeAt(0);
    out += character !== "\n" && isControl(code) ? " " : character;
  }
  const trimmed = out.trim();
  return trimmed ? sliceUnits(trimmed, max) : null;
}

const KEY = /^[A-Za-z][A-Za-z0-9_]{0,39}$/;
/** Une clé : d'état, de champ, de paramètre. */
export const readKey = (value: unknown): string | null =>
  typeof value === "string" && KEY.test(value) ? value : null;

const ID = /^[A-Za-z0-9_.:-]{1,80}$/;
/** L'identifiant d'un élément (un titre, une demande, un compte…). */
export const readId = (value: unknown): string | null => (typeof value === "string" && ID.test(value) ? value : null);

const TITLE_KEY = /^(movie|tv):[1-9][0-9]{0,9}$/;
/** Un titre TMDB, comme le contrat `titles` le nomme. */
export const readTitleKey = (value: unknown): string | null =>
  typeof value === "string" && TITLE_KEY.test(value) ? value : null;

export function readEnum<T extends string>(value: unknown, allowed: readonly T[]): T | null {
  return typeof value === "string" && (allowed as readonly string[]).includes(value) ? (value as T) : null;
}

export const readIcon = (value: unknown): ViewIcon | null => readEnum(value, VIEW_ICONS);

/** La place d'un outil dans sa rangée : `end` seulement s'il est dit, sinon le début. */
export const readAlign = (value: unknown): "start" | "end" => (value === "end" ? "end" : "start");

const TONES: readonly ViewTone[] = ["neutral", "info", "success", "warning", "danger", "brand"];
export const readTone = (value: unknown): ViewTone => readEnum(value, TONES) ?? "neutral";

const ACTION_TONES: readonly ViewActionTone[] = ["primary", "secondary", "danger", "quiet"];
export const readActionTone = (value: unknown): ViewActionTone => readEnum(value, ACTION_TONES) ?? "secondary";

/** Un nombre fini, ou rien. */
export const readNumber = (value: unknown): number | null =>
  typeof value === "number" && Number.isFinite(value) ? value : null;

/**
 * Une liste : chaque entrée lue, celles qui ne se lisent pas écartées, au plus
 * `max` gardées (les suivantes ignorées).
 */
export function readList<T>(value: unknown, max: number, read: (raw: unknown) => T | null): T[] {
  if (!Array.isArray(value)) return [];
  const out: T[] = [];
  for (const raw of value) {
    if (out.length >= max) break;
    const item = read(raw);
    if (item !== null) out.push(item);
  }
  return out;
}

/** Des lignes courtes (méta d'une carte). */
export const readLines = (value: unknown, max: number, length: number): string[] =>
  readList(value, max, (raw) => readLine(raw, length));

/**
 * Une table clé → texte (état, paramètres) : clés lues par `readKey`, valeurs
 * en texte de 200 unités au plus (une valeur plus longue est écartée, jamais
 * coupée : un identifiant coupé en désignerait un autre), 20 entrées au plus.
 */
export function readStringMap(value: unknown): Record<string, string> {
  const out: Record<string, string> = {};
  if (!isRecord(value)) return out;
  let count = 0;
  for (const key of Object.keys(value).sort()) {
    const text = value[key];
    if (count >= 20 || readKey(key) === null || typeof text !== "string" || text.length > 200) continue;
    out[key] = text;
    count += 1;
  }
  return out;
}

/** Une pastille : un libellé, et son ton (`neutral` par défaut). */
export function readBadge(value: unknown): ViewBadge | null {
  if (!isRecord(value)) return null;
  const label = readLine(value.label, 40);
  return label ? { label, tone: readTone(value.tone), icon: readIcon(value.icon) } : null;
}

export const readBadges = (value: unknown): ViewBadge[] => readList(value, 4, readBadge);

/**
 * Une progression : `value` entre 0 et 1 (bornée), ou `null` (indéterminée) ;
 * `etaSec` (0 à 10⁷) et `at` (millisecondes UTC, entier) vont ensemble, sinon aucun.
 */
/** Une part de 0 à 1, bornée ; illisible : rien. */
export function readShare(value: unknown): number | null {
  const share = readNumber(value);
  return share === null ? null : Math.min(1, Math.max(0, share));
}

export function readProgress(value: unknown): ViewProgress | null {
  if (!isRecord(value)) return null;
  const number = readNumber(value.value);
  if (number === null && value.value !== null) return null;
  const eta = readNumber(value.etaSec);
  const at = readNumber(value.at);
  const timed = eta !== null && eta >= 0 && eta <= 1e7 && at !== null && Number.isInteger(at) && at >= 0;
  return {
    value: number === null ? null : Math.min(1, Math.max(0, number)),
    label: readLine(value.label, 80),
    tone: readTone(value.tone),
    etaSec: timed ? eta : null,
    at: timed ? at : null,
  };
}
