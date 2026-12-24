/**
 * Une VUE servie par une extension, lue en entier : ce que l'app dessine. Un
 * document sans `contract: 1`, sans titre ou sans corps lisible est refusé
 * (`null`) — jamais une page à moitié. La réponse d'un geste, la page suivante
 * d'une collection et le bloc `views` du manifeste se lisent ici aussi.
 * Pendant Rust : `extensions/views/document.rs`.
 */

import {
  VIEW_CONTRACT, VIEW_RESERVED_PARAMS, type PluginViewsMeta, type ViewActionResult, type ViewOpen,
  type ViewPresentation, type ViewSlot, type ViewSlotPlace, type ViewTone,
} from "./viewContract";
import type { ViewDocument, ViewGridItem, ViewListItem, ViewMorePage, ViewWidth } from "./viewContractNodes";
import { AFTERS, PRESENTATIONS, readActions } from "./viewActions";
import { readGridItem, readItems, readListItem, readMore } from "./viewItems";
import { readImage, type ViewReadContext } from "./viewMedia";
import { readChildren, VIEW_MAX_NODES } from "./viewNodes";
import { readImageHost, readViewPath } from "./viewPath";
import { isRecord, readEnum, readLine, readList, readNumber, readParagraphs, readStringMap } from "./viewText";

/** Ce que la lecture sait de l'extension qui sert la vue. */
export interface ViewSource {
  pluginId: string;
  imageHosts: readonly string[];
}

const contextOf = (source: ViewSource): ViewReadContext => ({
  pluginId: source.pluginId,
  imageHosts: source.imageHosts,
  budget: { nodes: VIEW_MAX_NODES },
});

/** La relecture : 2 000 à 3 600 000 ms, entière ; sinon jamais. */
function readRefresh(value: unknown): number | null {
  const ms = readNumber(value);
  return ms !== null && Number.isInteger(ms) && ms >= 2000 && ms <= 3_600_000 ? ms : null;
}

/** L'état d'une vue, sans les paramètres que pose l'app. */
function readState(value: unknown): Record<string, string> {
  const state = readStringMap(value);
  for (const key of VIEW_RESERVED_PARAMS) delete state[key];
  return state;
}

/**
 * Une vue à ouvrir : sa route (sous la racine de l'extension), ses paramètres,
 * sa présentation — `fallback` quand elle n'est pas dite. Une route illisible :
 * rien à ouvrir.
 */
function readOpen(value: unknown, fallback: ViewPresentation): ViewOpen | null {
  if (!isRecord(value)) return null;
  const path = readViewPath(value.path);
  if (!path) return null;
  return { path, params: readStringMap(value.params), as: readEnum(value.as, PRESENTATIONS) ?? fallback };
}

const WIDTHS: readonly ViewWidth[] = ["narrow", "medium", "wide"];

export function readViewDocument(raw: unknown, source: ViewSource): ViewDocument | null {
  if (!isRecord(raw) || raw.contract !== VIEW_CONTRACT) return null;
  const title = readLine(raw.title, 80);
  if (!title) return null;
  const context = contextOf(source);
  const body = readChildren(raw.body, context, 1);
  if (body.length === 0) return null;
  return {
    contract: VIEW_CONTRACT,
    title,
    subtitle: readLine(raw.subtitle, 200),
    state: readState(raw.state),
    refreshMs: readRefresh(raw.refreshMs),
    toolbar: readActions(raw.toolbar, 4, context),
    body,
    width: readEnum(raw.width, WIDTHS),
    // À l'arrivée de la page : une feuille par-dessus elle, sauf si la vue dit « page ».
    open: readOpen(raw.open, "sheet"),
  };
}

/** La page suivante d'une liste ou d'une grille (`kind` : celle du nœud qui la demande). */
export function readMorePage(
  raw: unknown,
  kind: "list" | "grid",
  source: ViewSource,
): ViewMorePage<ViewListItem> | ViewMorePage<ViewGridItem> | null {
  if (!isRecord(raw) || !Array.isArray(raw.items)) return null;
  const context = contextOf(source);
  const more = readMore(raw.more);
  return kind === "list"
    ? { items: readItems(raw.items, context, 200, (item) => readListItem(item, context, (detail) => readChildren(detail, context, 2))), more }
    : { items: readItems(raw.items, context, 200, (item) => readGridItem(item, context)), more };
}

const SLOT_PLACES: readonly ViewSlotPlace[] = ["home", "title", "search"];
const TONES: readonly ViewTone[] = ["neutral", "info", "success", "warning", "danger", "brand"];

/**
 * La réponse d'un `call`. Un corps qui n'est pas un objet vaut `{ ok }` selon
 * le statut HTTP (2xx : réussi) ; un champ illisible vaut rien.
 */
export function readActionResult(value: unknown, httpOk: boolean, source: ViewSource): ViewActionResult {
  const body = isRecord(value) ? value : {};
  const ok = typeof body.ok === "boolean" ? body.ok && httpOk : httpOk;
  const error = typeof body.error === "string" && /^[a-z0-9_-]{1,40}$/.test(body.error) ? body.error : null;
  const open = readOpen(body.open, "page");
  return {
    ok,
    message: readParagraphs(body.message, 200),
    tone: readEnum(body.tone, TONES),
    image: readImage(body.image, contextOf(source)),
    error: ok ? null : error,
    after: readEnum(body.after, AFTERS),
    open: ok ? open : null,
  };
}

/**
 * Le bloc `views` d'un manifeste. `navPaths` : les `path` de ses `navItems`
 * qu'on montre — une page de vue n'existe que si la navigation la porte (ses
 * règles, admin compris, restent celles des `navItems`). `null` : pas de vues.
 */
export function readPluginViewsMeta(raw: unknown, navPaths: readonly string[]): PluginViewsMeta | null {
  if (!isRecord(raw) || raw.contract !== VIEW_CONTRACT) return null;
  const seen = new Set<string>();
  const pages = readList(raw.pages, 20, (page) => {
    if (!isRecord(page)) return null;
    const nav = typeof page.nav === "string" && navPaths.includes(page.nav) ? page.nav : null;
    const view = readViewPath(page.view);
    if (!nav || !view || seen.has(nav)) return null;
    seen.add(nav);
    const badge = readViewPath(page.badge);
    return { nav, view, ...(badge ? { badge } : {}) };
  });
  if (pages.length === 0) return null;
  const imageHosts = [...new Set(readList(raw.imageHosts, 10, readImageHost))];
  // Un emplacement par lieu (le premier gagne) ; aucun : absent du fil.
  const places = new Set<ViewSlotPlace>();
  const slots = readList(raw.slots, 10, (slot): ViewSlot | null => {
    if (!isRecord(slot)) return null;
    const place = readEnum(slot.place, SLOT_PLACES);
    const view = readViewPath(slot.view);
    if (!place || !view || places.has(place)) return null;
    places.add(place);
    return { place, view };
  });
  return { contract: VIEW_CONTRACT, pages, imageHosts, generation: readViewPath(raw.generation), ...(slots.length > 0 ? { slots } : {}) };
}
