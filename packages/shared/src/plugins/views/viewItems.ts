/**
 * Les ÉLÉMENTS des collections d'une vue — lignes de liste, cases de grille,
 * évènements de calendrier, diapositives — et ce qui les entoure (état vide,
 * page suivante, sélection). Pendant Rust : `extensions/views/item.rs`.
 */

import type { ViewMore } from "./viewContract";
import type {
  ViewBand, ViewCalendarEvent, ViewEmpty, ViewGridItem, ViewListItem, ViewNode, ViewSelect, ViewSlide,
} from "./viewContractNodes";
import { readAction, readActions, readCallActions } from "./viewActions";
import { LINE_KINDS, readFieldsAll } from "./viewFields";
import { readImage, readLogos, type ViewReadContext } from "./viewMedia";
import { readViewPath } from "./viewPath";
import {
  isRecord, readBadges, readIcon, readId, readLine, readLines, readNumber, readParagraphs, readProgress,
  readStringMap, readTitleKey, readTone,
} from "./viewText";

export function readEmpty(value: unknown, context: ViewReadContext): ViewEmpty | null {
  if (!isRecord(value)) return null;
  const title = readLine(value.title, 80);
  if (!title) return null;
  return { icon: readIcon(value.icon), title, text: readParagraphs(value.text, 300), action: readAction(value.action, context) };
}

export function readMore(value: unknown): ViewMore | null {
  if (!isRecord(value)) return null;
  const path = readViewPath(value.path);
  return path ? { path, params: readStringMap(value.params) } : null;
}

/** Le mode sélection : des gestes groupés (des `call`), 4 au plus ; aucun → pas de sélection. */
export function readSelect(value: unknown, context: ViewReadContext): ViewSelect | null {
  if (!isRecord(value)) return null;
  const actions = readCallActions(value.actions, 4, context);
  return actions.length > 0 ? { actions } : null;
}

/** Un total à dire (« 128 résultats ») : un entier de 0 à 10⁷. */
export function readTotal(value: unknown): number | null {
  const total = readNumber(value);
  return total !== null && Number.isInteger(total) && total >= 0 && total <= 1e7 ? total : null;
}

/** Les contrôles d'une ligne : chacun enregistre aussitôt ; illisibles → aucun. */
function readControls(value: unknown, context: ViewReadContext) {
  return value === undefined ? [] : (readFieldsAll(value, 4, LINE_KINDS, context, true) ?? []);
}

/** Une ligne ; `readDetail` lit son détail dépliable (des nœuds, un niveau plus bas). */
export function readListItem(
  value: unknown,
  context: ViewReadContext,
  readDetail: (raw: unknown) => ViewNode[],
): ViewListItem | null {
  if (!isRecord(value)) return null;
  const id = readId(value.id);
  const title = readLine(value.title, 120);
  if (!id || !title) return null;
  return {
    id,
    title,
    subtitle: readLine(value.subtitle, 200),
    text: readParagraphs(value.text, 600),
    image: readImage(value.image, context),
    icon: readIcon(value.icon),
    badges: readBadges(value.badges),
    meta: readLines(value.meta, 6, 80),
    logos: readLogos(value.logos, context),
    progress: readProgress(value.progress),
    subject: readTitleKey(value.subject),
    open: readAction(value.open, context),
    primary: readAction(value.primary, context),
    actions: readActions(value.actions, 6, context),
    controls: readControls(value.controls, context),
    detail: readDetail(value.detail),
  };
}

function readBand(value: unknown): ViewBand | null {
  if (!isRecord(value)) return null;
  const label = readLine(value.label, 30);
  if (!label) return null;
  const number = readNumber(value.value);
  const ratio = number === null ? null : Math.min(1, Math.max(0, number));
  return { label, tone: readTone(value.tone), value: ratio, icon: readIcon(value.icon) };
}

export function readGridItem(value: unknown, context: ViewReadContext): ViewGridItem | null {
  if (!isRecord(value)) return null;
  const id = readId(value.id);
  const title = readLine(value.title, 120);
  if (!id || !title) return null;
  const rating = readNumber(value.rating);
  return {
    id,
    title,
    subtitle: readLine(value.subtitle, 120),
    image: readImage(value.image, context),
    backdrop: readImage(value.backdrop, context),
    badges: readBadges(value.badges),
    band: readBand(value.band),
    lines: readLines(value.lines, 3, 80),
    logos: readLogos(value.logos, context),
    progress: readProgress(value.progress),
    rating: rating !== null && rating >= 0 && rating <= 10 ? rating : null,
    subject: readTitleKey(value.subject),
    open: readAction(value.open, context),
    primary: readAction(value.primary, context),
    actions: readActions(value.actions, 6, context),
  };
}

const DATE = /^[0-9]{4}-(0[1-9]|1[0-2])-(0[1-9]|[12][0-9]|3[01])$/;
const TIME = /^([01][0-9]|2[0-3]):[0-5][0-9]$/;

export function readCalendarEvent(value: unknown, context: ViewReadContext): ViewCalendarEvent | null {
  if (!isRecord(value)) return null;
  const id = readId(value.id);
  const title = readLine(value.title, 120);
  const date = typeof value.date === "string" && DATE.test(value.date) ? value.date : null;
  if (!id || !title || !date) return null;
  return {
    id,
    date,
    time: typeof value.time === "string" && TIME.test(value.time) ? value.time : null,
    title,
    subtitle: readLine(value.subtitle, 120),
    image: readImage(value.image, context),
    tone: readTone(value.tone),
    badges: readBadges(value.badges),
    logos: readLogos(value.logos, context),
    subject: readTitleKey(value.subject),
    open: readAction(value.open, context),
  };
}

export function readSlide(value: unknown, context: ViewReadContext): ViewSlide | null {
  if (!isRecord(value)) return null;
  const id = readId(value.id);
  const title = readLine(value.title, 120);
  if (!id || !title) return null;
  return {
    id,
    eyebrow: readLine(value.eyebrow, 60),
    title,
    subtitle: readLine(value.subtitle, 200),
    text: readParagraphs(value.text, 600),
    backdrop: readImage(value.backdrop, context),
    poster: readImage(value.poster, context),
    badges: readBadges(value.badges),
    subject: readTitleKey(value.subject),
    open: readAction(value.open, context),
    actions: readActions(value.actions, 3, context),
  };
}

/** Les éléments d'une collection : `max` au plus, identifiants distincts (le premier gagne), chacun compté au budget. */
export function readItems<T extends { id: string }>(
  value: unknown,
  context: ViewReadContext,
  max: number,
  read: (raw: unknown) => T | null,
): T[] {
  if (!Array.isArray(value)) return [];
  const out: T[] = [];
  const seen = new Set<string>();
  for (const raw of value) {
    if (out.length >= max || context.budget.nodes <= 0) break;
    const item = read(raw);
    if (item && !seen.has(item.id)) {
      seen.add(item.id);
      out.push(item);
      context.budget.nodes -= 1;
    }
  }
  return out;
}

