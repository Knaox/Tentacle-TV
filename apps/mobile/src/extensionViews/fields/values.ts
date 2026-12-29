/** MONTRER la valeur d'un champ sans rien croire : un texte, un nombre, un oui ou non, des choix, une plage. Ce qui part d'un formulaire, le moteur le dit (`useForm`). */
import type { ViewField, ViewValue } from "../types";

export const textOf = (value: ViewValue): string => (typeof value === "string" ? value : typeof value === "number" ? String(value) : "");
export const boolOf = (value: ViewValue): boolean => value === true || value === "1" || value === "true" || (typeof value === "number" && value !== 0);
export const listOf = (value: ViewValue): string[] => (Array.isArray(value) ? value.map(String) : typeof value === "string" ? value.split(",").filter(Boolean) : []);

/** Ce qu'on a tapé dans un champ de nombre : « 6,5 » vaut 6,5 ; autre chose, rien. */
export function numberOf(value: ViewValue): number | null {
  if (typeof value === "number") return value;
  if (typeof value !== "string" || value.trim() === "") return null;
  const read = Number(value.trim().replace(",", "."));
  return Number.isFinite(read) ? read : null;
}

export interface Bounds { min: number; max: number; step: number }
export function boundsOf({ min, max, step }: Pick<ViewField, "min" | "max" | "step">): Bounds {
  const low = min ?? 0;
  return { min: low, max: Math.max(low, max ?? low + 1), step: step && step > 0 ? step : 1 };
}

/** Les deux bouts d'une plage, dans l'ordre et entre ses bornes. */
export function rangeOf(value: ViewValue, { min, max }: Pick<Bounds, "min" | "max">): [number, number] {
  const parts = (Array.isArray(value) ? value : typeof value === "string" ? value.split(",") : []).map((one) => numberOf(one)).filter((one): one is number => one !== null);
  const held = (raw: number) => Math.min(max, Math.max(min, raw));
  const low = held(parts[0] ?? min), high = held(parts[1] ?? max);
  return [Math.min(low, high), Math.max(low, high)];
}

/** Un nombre écrit comme on le lit ici. */
export function shownNumber(value: number, language: string): string {
  const text = String(Math.round(value * 100) / 100);
  return language.startsWith("fr") ? text.replace(".", ",") : text;
}
