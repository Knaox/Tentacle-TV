/**
 * Un compte dans une phrase, écrit comme la langue écrit ses milliers : « 3 000 titres », « 3,000 titles ». Le nombre choisit
 * le pluriel, sa forme écrite prend sa place dans le texte : `t("library:titles", counted(3000))`.
 */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";

/** Un `type`, pas une `interface` : i18next n'accepte que des options ouvertes. */
export type Counted = { count: number; replace: { count: string } };

export function countsIn(locale: string): { written: (value: number) => string; counted: (count: number) => Counted } {
  const format = new Intl.NumberFormat(locale);
  const written = (value: number) => format.format(value);
  return { written, counted: (count) => ({ count, replace: { count: written(count) } }) };
}

export function useCounts() {
  const { i18n } = useTranslation();
  return useMemo(() => countsIn(i18n.language), [i18n.language]);
}
