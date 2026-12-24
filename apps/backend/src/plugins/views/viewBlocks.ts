/**
 * Les BLOCS composés d'une vue — calendrier, carrousel, filtres, tableau,
 * étapes, tuiles, faits —, lus un à un comme les autres nœuds. Un bloc qui a
 * des enfants les fait lire par `readChildren` (donné par `viewNodes.ts`).
 * Pendant Rust : `extensions/views/block.rs`.
 */

import type { ViewNode, ViewCalendarMode, ViewColumn, ViewFilterSection, ViewRow, ViewCell } from "./viewContractNodes";
import { readAction, readActions } from "./viewActions";
import { FILTER_KINDS, LINE_KINDS, readField, readFieldsAll } from "./viewFields";
import { readCalendarEvent, readEmpty, readItems, readSlide, readTotal, STEP_STATES } from "./viewItems";
import type { ViewReadContext } from "./viewMedia";
import {
  isRecord, readAlign, readBadge, readEnum, readId, readKey, readLine, readList, readParagraphs, readTone,
} from "./viewText";

type Json = Record<string, unknown>;
type ReadChildren = (raw: unknown) => ViewNode[];

const MODES: readonly ViewCalendarMode[] = ["month", "week", "agenda"];
const PERIOD = /^[0-9A-Za-z_:-]{1,20}$/;
const period = (value: unknown): string | null => (typeof value === "string" && PERIOD.test(value) ? value : null);

/** Le calendrier : l'extension dit la période, son titre, et les périodes voisines — l'app ne calcule rien. */
export function readCalendar(v: Json, context: ViewReadContext): ViewNode | null {
  const mode = readEnum(v.mode, MODES);
  const param = readKey(v.param);
  const value = period(v.value);
  const title = readLine(v.title, 60);
  if (!mode || !param || !value || !title) return null;
  return {
    kind: "calendar",
    mode,
    param,
    value,
    title,
    prev: period(v.prev),
    next: period(v.next),
    today: period(v.today),
    events: readItems(v.events, context, 500, (raw) => readCalendarEvent(raw, context)),
  };
}

export function readCarousel(v: Json, context: ViewReadContext): ViewNode | null {
  const slides = readItems(v.slides, context, 10, (raw) => readSlide(raw, context));
  return slides.length > 0 ? { kind: "carousel", slides } : null;
}

/**
 * Les filtres : des sections (une barre simple = une section sans titre), des
 * clés distinctes dans tout le bloc, TOUT OU RIEN par section.
 */
export function readFilters(v: Json, context: ViewReadContext): ViewNode | null {
  const keys = new Set<string>();
  const sections = readList(v.sections, 12, (raw): ViewFilterSection | null => {
    if (!isRecord(raw)) return null;
    const fields = readFieldsAll(raw.fields, 8, FILTER_KINDS, context);
    if (!fields || fields.some((field) => keys.has(field.key))) return null;
    for (const field of fields) keys.add(field.key);
    return { title: readLine(raw.title, 60), summary: readLine(raw.summary, 80), collapsed: raw.collapsed === true, fields };
  });
  if (sections.length === 0) return null;
  return {
    kind: "filters", sections, resultCount: readTotal(v.resultCount), live: v.live !== false, align: readAlign(v.align),
    // Additif (24/12) : absent du fil tant qu'il n'est pas posé.
    ...(v.look === "panel" || v.look === "chips" ? { look: v.look } : {}),
  };
}

function readColumn(value: unknown): ViewColumn | null {
  if (!isRecord(value)) return null;
  const key = readKey(value.key);
  const label = readLine(value.label, 40);
  return key && label ? { key, label, align: value.align === "end" ? "end" : "start" } : null;
}

function readCell(value: unknown, context: ViewReadContext): ViewCell {
  if (typeof value === "string") return { text: readLine(value, 120), badge: null, control: null };
  if (!isRecord(value)) return { text: null, badge: null, control: null };
  const control = isRecord(value.control) ? readField(value.control, context, true) : null;
  return {
    text: readLine(value.text, 120),
    badge: readBadge(value.badge),
    control: control && LINE_KINDS.includes(control.kind) ? control : null,
  };
}

/** Le tableau : 1 à 8 colonnes, une cellule par colonne (les manquantes vides, les surnuméraires ignorées). */
export function readTable(v: Json, context: ViewReadContext): ViewNode | null {
  const columns = readList(v.columns, 8, readColumn);
  if (columns.length === 0) return null;
  const rows = readItems(v.rows, context, 200, (raw): ViewRow | null => {
    if (!isRecord(raw)) return null;
    const id = readId(raw.id);
    if (!id) return null;
    const cells = Array.isArray(raw.cells) ? raw.cells : [];
    return {
      id,
      cells: columns.map((_, index) => readCell(cells[index], context)),
      open: readAction(raw.open, context),
      actions: readActions(raw.actions, 3, context),
    };
  });
  return { kind: "table", columns, rows, empty: readEmpty(v.empty, context) };
}

export function readSteps(v: Json, readChildren: ReadChildren): ViewNode | null {
  const items = readList(v.items, 12, (raw) => {
    if (!isRecord(raw)) return null;
    const title = readLine(raw.title, 80);
    const state = readEnum(raw.state, STEP_STATES);
    return title && state ? { title, state, text: readParagraphs(raw.text, 600), children: readChildren(raw.children) } : null;
  });
  return items.length > 0 ? { kind: "steps", items } : null;
}

export function readStats(v: Json): ViewNode | null {
  const items = readList(v.items, 8, (raw) => {
    if (!isRecord(raw)) return null;
    const label = readLine(raw.label, 40);
    const shown = readLine(raw.value, 40);
    return label && shown ? { label, value: shown, hint: readLine(raw.hint, 120), tone: readTone(raw.tone) } : null;
  });
  return items.length > 0 ? { kind: "stats", items } : null;
}

export function readFacts(v: Json): ViewNode | null {
  const rows = readList(v.rows, 30, (raw) => {
    if (!isRecord(raw)) return null;
    const label = readLine(raw.label, 60);
    const shown = readLine(raw.value, 200);
    return label && shown ? { label, value: shown, tone: readTone(raw.tone) } : null;
  });
  return rows.length > 0 ? { kind: "facts", rows } : null;
}
