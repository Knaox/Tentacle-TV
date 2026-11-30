/**
 * Les GESTES d'une vue : un bouton, ce qu'il fait, et sa confirmation. Un
 * geste qui ne se lit pas n'existe pas (son bouton non plus). Le seul geste
 * qui fait partir une requête est `call`, vers une route de l'extension
 * (`viewPath.ts`) ; les autres sont des destinations ou des gestes de l'app.
 * Pendant Rust : `extensions/views/action.rs`.
 */

import type {
  ViewAction, ViewAfter, ViewConfirm, ViewDo, ViewMethod, ViewOpenTarget, ViewPresentation, ViewTitleAct, ViewValue,
} from "./viewContract";
import { CONFIRM_KINDS, readFieldsAll } from "./viewFields";
import type { ViewReadContext } from "./viewMedia";
import { readExternalUrl, readPathTemplate, readViewPath, templateKeys } from "./viewPath";
import {
  isRecord, readActionTone, readEnum, readIcon, readId, readKey, readLine, readParagraphs, readStringMap, readTitleKey,
} from "./viewText";

const METHODS: readonly ViewMethod[] = ["GET", "POST", "PUT", "PATCH", "DELETE"];
export const AFTERS: readonly ViewAfter[] = ["refresh", "close", "back", "none"];
export const PRESENTATIONS: readonly ViewPresentation[] = ["page", "sheet"];
const TITLE_ACTS: readonly ViewTitleAct[] = ["open", "play", "trailer", "rate", "watchlist", "like"];

/** Une valeur de corps : scalaire, liste de textes (200 unités chacun), liste de nombres ; 50 éléments au plus. */
export function readValue(raw: unknown): ViewValue | undefined {
  if (raw === null || typeof raw === "boolean") return raw;
  if (typeof raw === "number") return Number.isFinite(raw) ? raw : undefined;
  if (typeof raw === "string") return raw.length <= 2000 ? raw : undefined;
  if (!Array.isArray(raw) || raw.length > 50) return undefined;
  if (raw.every((item) => typeof item === "string" && item.length <= 200)) return raw as string[];
  if (raw.every((item) => typeof item === "number" && Number.isFinite(item))) return raw as number[];
  return undefined;
}

/** Le corps fixe d'un `call` : 20 clés au plus. */
export function readBody(value: unknown): Record<string, ViewValue> {
  const out: Record<string, ViewValue> = {};
  if (!isRecord(value)) return out;
  let count = 0;
  for (const key of Object.keys(value).sort()) {
    if (count >= 20 || readKey(key) === null) continue;
    const kept = readValue(value[key]);
    if (kept === undefined) continue;
    out[key] = kept;
    count += 1;
  }
  return out;
}

/** Une confirmation : `undefined` si elle ne se lit pas (le geste est alors retiré). */
function readConfirm(value: unknown, context: ViewReadContext): ViewConfirm | null | undefined {
  if (value === undefined || value === null) return null;
  if (!isRecord(value)) return undefined;
  const title = readLine(value.title, 80);
  const confirm = readLine(value.confirm, 40);
  // Une liste vide vaut l'absence : une confirmation sans champ.
  const empty = value.fields === undefined || (Array.isArray(value.fields) && value.fields.length === 0);
  const fields = empty ? [] : readFieldsAll(value.fields, 8, CONFIRM_KINDS, context);
  if (!title || !confirm || !fields) return undefined;
  return { title, text: readParagraphs(value.text, 400), confirm, fields };
}

function readTarget(value: unknown): ViewOpenTarget | null {
  if (!isRecord(value)) return null;
  if (value.kind === "item") {
    const id = readId(value.id);
    return id ? { kind: "item", id } : null;
  }
  if (value.kind === "page") {
    const path = readViewPath(value.path);
    return path ? { kind: "page", path, params: readStringMap(value.params) } : null;
  }
  return null;
}

/** Ce que fait un geste, ou `null`. Un `call` dont un `{clé}` n'a pas de valeur n'existe pas. */
export function readDo(value: unknown): ViewDo | null {
  if (!isRecord(value)) return null;
  switch (value.kind) {
    case "call": {
      const method = readEnum(value.method, METHODS);
      const path = readPathTemplate(value.path);
      if (!method || !path) return null;
      const params = readStringMap(value.params);
      if (templateKeys(path).some((key) => !Object.prototype.hasOwnProperty.call(params, key))) return null;
      return { kind: "call", method, path, params, body: readBody(value.body), after: readEnum(value.after, AFTERS) ?? "refresh" };
    }
    case "view": {
      const path = readViewPath(value.path);
      return path
        ? { kind: "view", path, params: readStringMap(value.params), as: readEnum(value.as, PRESENTATIONS) ?? "page" }
        : null;
    }
    case "state": {
      const set = readStringMap(value.set);
      return Object.keys(set).length > 0 ? { kind: "state", set } : null;
    }
    case "open": {
      const target = readTarget(value.target);
      return target ? { kind: "open", target } : null;
    }
    case "title": {
      const act = readEnum(value.act, TITLE_ACTS);
      const title = readTitleKey(value.title);
      return act && title ? { kind: "title", act, title } : null;
    }
    case "external": {
      const url = readExternalUrl(value.url);
      return url ? { kind: "external", url } : null;
    }
    case "copy": {
      const text = typeof value.text === "string" && value.text.length > 0 && value.text.length <= 4000 ? value.text : null;
      return text ? { kind: "copy", text } : null;
    }
    case "refresh":
      return { kind: "refresh" };
    default:
      return null;
  }
}

const ACTION_ID = /^[A-Za-z0-9_-]{1,40}$/;

/** Un geste : un identifiant, un libellé, ce qu'il fait — sinon rien. */
export function readAction(value: unknown, context: ViewReadContext): ViewAction | null {
  if (!isRecord(value) || typeof value.id !== "string" || !ACTION_ID.test(value.id)) return null;
  const label = readLine(value.label, 40);
  const action = readDo(value.do);
  const confirm = readConfirm(value.confirm, context);
  if (!label || !action || confirm === undefined) return null;
  return {
    id: value.id,
    label,
    icon: readIcon(value.icon),
    tone: readActionTone(value.tone),
    confirm,
    disabled: value.disabled === true,
    pressed: typeof value.pressed === "boolean" ? value.pressed : null,
    do: action,
  };
}

/** Les gestes d'un bloc, `max` au plus, identifiants distincts (le premier gagne). */
export function readActions(value: unknown, max: number, context: ViewReadContext): ViewAction[] {
  if (!Array.isArray(value)) return [];
  const out: ViewAction[] = [];
  const seen = new Set<string>();
  for (const raw of value) {
    if (out.length >= max) break;
    const action = readAction(raw, context);
    if (action && !seen.has(action.id)) {
      seen.add(action.id);
      out.push(action);
    }
  }
  return out;
}

/** Un geste qui DOIT faire partir une requête (envoi d'un formulaire, note, changement d'un champ). */
export function readCallAction(value: unknown, context: ViewReadContext): ViewAction | null {
  const action = readAction(value, context);
  return action && action.do.kind === "call" ? action : null;
}

/** Des gestes qui font tous partir une requête (gestes groupés d'une sélection). */
export function readCallActions(value: unknown, max: number, context: ViewReadContext): ViewAction[] {
  return readActions(value, max, context).filter((action) => action.do.kind === "call");
}
