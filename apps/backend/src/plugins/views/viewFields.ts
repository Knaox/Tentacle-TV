/**
 * Les CHAMPS d'une vue : d'un formulaire, d'une barre de filtres, d'une ligne
 * ou d'une cellule, d'une feuille de confirmation. Un champ qui ne se lit pas
 * n'existe pas ; un bloc de champs se lit TOUT OU RIEN — il enregistrerait une
 * configuration à moitié. Un secret ne redescend jamais : seulement
 * `secretSet`. Pendant Rust : `extensions/views/field.rs`.
 */

import type { ViewField, ViewFieldKind, ViewOption, ViewValue } from "./viewContract";
import { readCallAction } from "./viewActions";
import { readImage, type ViewReadContext } from "./viewMedia";
import { isRecord, readEnum, readKey, readLine, readList, readNumber } from "./viewText";

const KINDS: readonly ViewFieldKind[] = [
  "text", "search", "url", "secret", "number", "slider", "range", "textarea", "toggle", "select", "multiselect",
];
/** Une barre de filtres : des champs dont la valeur tient dans l'état d'une vue. */
export const FILTER_KINDS: readonly ViewFieldKind[] = ["search", "select", "toggle", "multiselect", "slider", "range"];
/** Une ligne de liste, une cellule : chaque champ enregistre aussitôt (`change`). */
export const LINE_KINDS: readonly ViewFieldKind[] = ["toggle", "select", "number", "text"];
/** Une feuille de confirmation (« quelles saisons ? »). */
export const CONFIRM_KINDS: readonly ViewFieldKind[] = ["toggle", "select", "multiselect", "text", "number", "textarea"];

function readOption(value: unknown, context: ViewReadContext): ViewOption | null {
  if (!isRecord(value) || typeof value.value !== "string" || value.value.length > 200) return null;
  const label = readLine(value.label, 60);
  if (!label) return null;
  return {
    value: value.value,
    label,
    hint: readLine(value.hint, 120),
    image: readImage(value.image, context),
    disabled: value.disabled === true,
  };
}

/** La valeur posée d'un champ, selon sa sorte ; illisible → la valeur vide de la sorte. */
function readFieldValue(kind: ViewFieldKind, raw: unknown, options: ViewOption[]): ViewValue {
  switch (kind) {
    case "secret":
      return null;
    case "toggle":
      return raw === true;
    case "number":
    case "slider":
      return readNumber(raw);
    case "range": {
      const ok = Array.isArray(raw) && raw.length === 2 && raw.every((n) => readNumber(n) !== null) && raw[0] <= raw[1];
      return ok ? [raw[0] as number, raw[1] as number] : [];
    }
    case "select":
      return typeof raw === "string" && options.some((option) => option.value === raw) ? raw : null;
    case "multiselect":
      return Array.isArray(raw) ? options.map((option) => option.value).filter((value) => raw.includes(value)) : [];
    case "textarea":
      return typeof raw === "string" && raw.length <= 4000 ? raw : "";
    default:
      return typeof raw === "string" && raw.length <= 500 ? raw : "";
  }
}

/** Un champ, ou `null`. `inline` : un champ de ligne ou de cellule, qui doit enregistrer par `change`. */
export function readField(value: unknown, context: ViewReadContext, inline = false): ViewField | null {
  if (!isRecord(value)) return null;
  const key = readKey(value.key);
  const kind = readEnum(value.kind, KINDS);
  const label = readLine(value.label, 60);
  if (!key || !kind || !label) return null;
  const choice = kind === "select" || kind === "multiselect";
  const options = choice ? readList(value.options, 50, (raw) => readOption(raw, context)) : [];
  if (choice && options.length === 0) return null;
  const numeric = kind === "number" || kind === "slider" || kind === "range";
  const min = numeric ? readNumber(value.min) : null;
  const max = numeric ? readNumber(value.max) : null;
  if ((kind === "slider" || kind === "range") && !(min !== null && max !== null && min < max)) return null;
  const change = isRecord(value.change) ? readCallAction(value.change, context) : null;
  if (inline && !change) return null;
  const debounce = readNumber(value.debounceMs);
  const typed = kind === "search" || kind === "text";
  return {
    key,
    kind,
    label,
    hint: readLine(value.hint, 300),
    placeholder: readLine(value.placeholder, 120),
    required: value.required === true,
    value: readFieldValue(kind, value.value, options),
    secretSet: kind === "secret" && value.secretSet === true,
    options,
    min,
    max,
    step: numeric ? readNumber(value.step) : null,
    debounceMs: typed && debounce !== null && Number.isInteger(debounce) && debounce >= 0 && debounce <= 2000 ? debounce : null,
    change: inline ? change : null,
  };
}

/**
 * Les champs d'un bloc — TOUT OU RIEN : un seul illisible, deux qui partagent
 * une clé, une sorte interdite, et le bloc n'a aucun champ (`null`).
 */
export function readFieldsAll(
  value: unknown,
  max: number,
  allowed: readonly ViewFieldKind[] | null,
  context: ViewReadContext,
  inline = false,
): ViewField[] | null {
  if (!Array.isArray(value) || value.length === 0 || value.length > max) return null;
  const fields: ViewField[] = [];
  const keys = new Set<string>();
  for (const raw of value) {
    const field = readField(raw, context, inline);
    if (!field || keys.has(field.key) || (allowed && !allowed.includes(field.kind))) return null;
    keys.add(field.key);
    fields.push(field);
  }
  return fields;
}
