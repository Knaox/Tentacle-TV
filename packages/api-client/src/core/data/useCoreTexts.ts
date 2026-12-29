/**
 * LES TEXTES, écrits par le moteur et par lot : dates, horloges d'un média, jours, durées, tailles. Un tableau en entrée, un tableau
 * dans le même ordre en sortie, une seule demande — une fois par écran ou par liste, jamais par ligne.
 *
 * La langue et le fuseau de l'appareil sont posés ici. Le plus souvent, inutile : la vue rendue par le moteur porte
 * déjà ses textes. Tant que le moteur n'a pas répondu, chaque texte est vide ; ensuite, les textes d'avant restent
 * montrés pendant qu'une liste changée se réécrit.
 */
import { useMemo, useRef, useSyncExternalStore } from "react";
import type { Intent } from "@tentacle-tv/core";
import type { DurationAsk } from "@tentacle-tv/core/generated/DurationAsk";
import type { WhenStyle } from "@tentacle-tv/core/generated/WhenStyle";
import { i18n } from "@tentacle-tv/shared";
import { useCoreQuery } from "./useCoreQuery";

type TextIntent = Extract<Intent, { domain: "text"; type: "whenTexts" | "dayTexts" | "mediaClocks" | "durationTexts" | "sizeTexts" }>;

/** Les minutes à ajouter à l'heure universelle, À CET INSTANT (l'heure d'été n'est pas celle d'aujourd'hui). */
const offsetAt = (atMs: number): number => {
  const minutes = -new Date(atMs).getTimezoneOffset();
  return Number.isFinite(minutes) ? minutes : 0;
};

/** Une ligne par demande ; `""` pour ce qui n'est pas encore écrit, ou qui n'est pas une date. */
function useTexts(intent: TextIntent | null, count: number): string[] {
  const asked = useCoreQuery(intent);
  const shown = useRef<readonly (string | null)[]>([]);
  if (asked.status === "ready") shown.current = asked.data;
  const texts = shown.current;
  return useMemo(() => Array.from({ length: count }, (_, index) => texts[index] ?? ""), [texts, count]);
}

function followLanguage(listener: () => void): () => void {
  i18n.on("languageChanged", listener);
  return () => i18n.off("languageChanged", listener);
}

/** Avant que les textes de l'app ne soient prêts : le français, comme elle. */
const language = (): string => i18n.language || "fr";
const useLanguage = (): string => useSyncExternalStore(followLanguage, language, language);

/** Des instants (millisecondes universelles) ; `atMs: null` : pas de date, texte vide. */
export function useWhenTexts(items: readonly { atMs: number | null; style: WhenStyle }[]): string[] {
  const lang = useLanguage();
  const asks = items.map(({ atMs, style }) => ({ atMs: atMs ?? Number.NaN, offsetMinutes: atMs === null ? 0 : offsetAt(atMs), style }));
  const known = asks.filter((ask) => Number.isFinite(ask.atMs));
  const texts = useTexts(known.length > 0 ? { domain: "text", type: "whenTexts", lang, items: known } : null, known.length);
  let next = 0;
  return asks.map((ask) => (Number.isFinite(ask.atMs) ? (texts[next++] ?? "") : ""));
}

/** Des jours sans heure, « 2026-12-25 ». */
export function useDayTexts(items: readonly { day: string; style: WhenStyle }[]): string[] {
  const lang = useLanguage();
  return useTexts(items.length > 0 ? { domain: "text", type: "dayTexts", lang, items: [...items] } : null, items.length);
}

/** Des positions et des durées d'un média, en secondes : « 1:05:09 », « 4:07 ». */
export function useClockTexts(seconds: readonly number[]): string[] {
  return useTexts(seconds.length > 0 ? { domain: "text", type: "mediaClocks", seconds: [...seconds] } : null, seconds.length);
}

/** Des durées en millisecondes : « 1 h 05 » (`length`), « moins d'une minute » (`wait`)… ; négative, texte vide. */
export function useDurationTexts(items: readonly DurationAsk[]): string[] {
  const lang = useLanguage();
  return useTexts(items.length > 0 ? { domain: "text", type: "durationTexts", lang, items: [...items] } : null, items.length);
}

/** Des tailles en octets : « 4,8 Go », « 710 Mo » ; `null` : « Taille inconnue ». */
export function useSizeTexts(bytes: readonly (number | null)[]): string[] {
  const lang = useLanguage();
  return useTexts(bytes.length > 0 ? { domain: "text", type: "sizeTexts", lang, bytes: [...bytes] } : null, bytes.length);
}
