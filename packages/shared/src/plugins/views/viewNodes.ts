/**
 * Les NŒUDS d'une vue, lus un à un : un nœud qui ne se lit pas disparaît, le
 * reste de la vue demeure. Six niveaux d'imbrication au plus, 1 500 nœuds en
 * tout (éléments des collections compris) : au-delà, la lecture s'arrête.
 * Pendant Rust : `extensions/views/node.rs`.
 */

import type {
  ViewActionsStyle, ViewGridLayout, ViewNode, ViewTab, ViewTabsStyle, ViewTextStyle, ViewThumb,
} from "./viewContractNodes";
import { readAction, readActions, readCallAction } from "./viewActions";
import { readCalendar, readCarousel, readFacts, readFilters, readStats, readSteps, readTable } from "./viewBlocks";
import { readFieldsAll } from "./viewFields";
import { journey, logo, readEmpty, readGridItem, readItems, readListItem, readMore, readSelect, readTotal } from "./viewItems";
import { readImage, readLogos, type ViewReadContext } from "./viewMedia";
import {
  isRecord, readAlign, readBadge, readBadges, readEnum, readIcon, readKey, readLine, readLines, readList, readNumber,
  readParagraphs, readProgress, readTitleKey, readTone,
} from "./viewText";

export const VIEW_MAX_DEPTH = 6;
export const VIEW_MAX_NODES = 1500;

const STYLES: readonly ViewTextStyle[] = ["body", "caption", "title", "heading"];
const LAYOUTS: readonly ViewGridLayout[] = ["poster", "landscape", "square", "round"];
const THUMBS: readonly ViewThumb[] = ["square", "poster", "round", "wide"];
const ACTION_STYLES: readonly ViewActionsStyle[] = ["buttons", "tiles"];
const TABS_STYLES: readonly ViewTabsStyle[] = ["tabs", "segmented", "pills"];
const FORM_ID = /^[A-Za-z0-9_-]{1,40}$/;

/** Les enfants d'un bloc (60 au plus), au niveau `depth`. */
export function readChildren(value: unknown, context: ViewReadContext, depth: number): ViewNode[] {
  if (depth > VIEW_MAX_DEPTH) return [];
  return readList(value, 60, (raw) => readNode(raw, context, depth));
}

function readTab(value: unknown): ViewTab | null {
  if (!isRecord(value) || typeof value.value !== "string" || value.value.length > 200) return null;
  const label = readLine(value.label, 40);
  return label ? { value: value.value, label, badge: readBadge(value.badge), icon: readIcon(value.icon) } : null;
}

/** Un nombre de lignes avant « Lire la suite » : 1 à 20, entier. */
function readClamp(value: unknown): number | null {
  const lines = readNumber(value);
  return lines !== null && Number.isInteger(lines) && lines >= 1 && lines <= 20 ? lines : null;
}

/** Un nœud, ou `null`. `depth` : son niveau (1 pour le corps de la vue). */
export function readNode(value: unknown, context: ViewReadContext, depth: number): ViewNode | null {
  if (!isRecord(value) || context.budget.nodes <= 0) return null;
  context.budget.nodes -= 1;
  const v = value;
  const children = (raw: unknown) => readChildren(raw, context, depth + 1);
  switch (v.kind) {
    case "text": {
      const text = readParagraphs(v.text, 4000);
      return text
        ? { kind: "text", text, style: readEnum(v.style, STYLES) ?? "body", tone: readTone(v.tone), clamp: readClamp(v.clamp) }
        : null;
    }
    case "section":
      return {
        kind: "section",
        title: readLine(v.title, 80),
        // Une phrase d'introduction entière (« Qui peut…, combien…, et qui… ») : 300.
        subtitle: readLine(v.subtitle, 300),
        collapsed: typeof v.collapsed === "boolean" ? v.collapsed : null,
        actions: readActions(v.actions, 4, context),
        children: children(v.children),
        icon: readIcon(v.icon),
        // Additif (29/11) : absent du fil tant qu'il n'est pas posé.
        ...(v.look === "settings" || v.look === "card" ? { look: v.look } : {}),
      };
    case "columns": {
      const nodes = children(v.children).slice(0, 4);
      // `aside` : absent du fil tant qu'il n'est pas posé (une app d'avant montre des colonnes égales).
      return nodes.length > 0 ? { kind: "columns", children: nodes, ...(v.aside === true && nodes.length > 1 ? { aside: true } : {}) } : null;
    }
    case "header": {
      const title = readLine(v.title, 120);
      if (!title) return null;
      return {
        kind: "header",
        eyebrow: readLine(v.eyebrow, 60),
        title,
        subtitle: readLine(v.subtitle, 200),
        image: readImage(v.image, context),
        backdrop: readImage(v.backdrop, context),
        meta: readLines(v.meta, 8, 60),
        text: readParagraphs(v.text, 2000),
        badges: readBadges(v.badges),
        logos: readLogos(v.logos, context),
        subject: readTitleKey(v.subject),
        open: readAction(v.open, context),
        actions: readActions(v.actions, 6, context),
        // Additif (29/11) : absent du fil tant qu'il n'est pas posé.
        ...(readIcon(v.icon) ? { icon: readIcon(v.icon) } : {}),
        // Additifs (24/12), de même.
        ...logo(v.logo, context),
        ...journey(v.journey),
      };
    }
    case "tabs": {
      const param = readKey(v.param);
      const tabs = readList(v.tabs, 12, readTab);
      if (!param || tabs.length < 2) return null;
      const selected = typeof v.selected === "string" && tabs.some((tab) => tab.value === v.selected) ? v.selected : null;
      const style = readEnum(v.style, TABS_STYLES) ?? "tabs";
      return { kind: "tabs", param, style, selected, tabs, sticky: v.sticky === true, align: readAlign(v.align) };
    }
    case "list":
      return {
        kind: "list",
        total: readTotal(v.total),
        items: readItems(v.items, context, 200, (raw) => readListItem(raw, context, children)),
        empty: readEmpty(v.empty, context),
        more: readMore(v.more),
        select: readSelect(v.select, context),
        thumb: readEnum(v.thumb, THUMBS) ?? "square",
        // Additif (24/12) : absent du fil tant qu'il n'est pas posé.
        ...(v.look === "rows" || v.look === "wall" ? { look: v.look } : {}),
      };
    case "grid":
      return {
        kind: "grid",
        layout: readEnum(v.layout, LAYOUTS) ?? "poster",
        row: v.row === true,
        total: readTotal(v.total),
        items: readItems(v.items, context, 200, (raw) => readGridItem(raw, context)),
        empty: readEmpty(v.empty, context),
        more: readMore(v.more),
        select: readSelect(v.select, context),
        seeAll: readAction(v.seeAll, context),
      };
    case "carousel":
      return readCarousel(v, context);
    case "calendar":
      return readCalendar(v, context);
    case "rating": {
      const min = readNumber(v.min) ?? 0.5;
      const max = readNumber(v.max) ?? 10;
      const step = readNumber(v.step) ?? 0.5;
      const submit = readCallAction(v.submit, context);
      if (!submit || !(min >= 0 && max <= 10 && min < max && step > 0 && step <= max - min)) return null;
      const value = readNumber(v.value);
      return {
        kind: "rating",
        label: readLine(v.label, 60),
        value: value !== null && value >= min && value <= max ? value : null,
        min,
        max,
        step,
        submit,
        clear: readCallAction(v.clear, context),
      };
    }
    case "form": {
      const id = typeof v.id === "string" && FORM_ID.test(v.id) ? v.id : null;
      const fields = readFieldsAll(v.fields, 12, null, context);
      const submit = readCallAction(v.submit, context);
      return id && fields && submit
        ? { kind: "form", id, fields, submit, secondary: readActions(v.secondary, 3, context) }
        : null;
    }
    case "filters":
      return readFilters(v, context);
    case "table":
      return readTable(v, context);
    case "notice": {
      const text = readParagraphs(v.text, 1000);
      return text
        ? { kind: "notice", tone: readTone(v.tone), title: readLine(v.title, 80), text, actions: readActions(v.actions, 3, context) }
        : null;
    }
    case "stats":
      return readStats(v);
    case "facts":
      return readFacts(v);
    case "progress": {
      const progress = readProgress(v);
      return progress ? { kind: "progress", progress } : null;
    }
    case "steps":
      return readSteps(v, children);
    case "code": {
      const text = typeof v.text === "string" && v.text.length > 0 && v.text.length <= 4000 ? v.text : null;
      return text ? { kind: "code", text, copy: v.copy === true } : null;
    }
    case "image": {
      const image = readImage(v.image, context);
      return image ? { kind: "image", image, caption: readLine(v.caption, 200) } : null;
    }
    case "actions": {
      const items = readActions(v.items, 6, context);
      return items.length > 0 ? { kind: "actions", items, style: readEnum(v.style, ACTION_STYLES) ?? "buttons" } : null;
    }
    case "empty": {
      // La forme à plat (`{ kind, title, … }`), ou celle que la lecture RENVOIE (`{ kind, empty: { … } }`).
      const empty = readEmpty(isRecord(v.empty) ? v.empty : v, context);
      return empty ? { kind: "empty", empty } : null;
    }
    case "divider":
      return { kind: "divider" };
    default:
      return null;
  }
}
