/** Octave mobile — « 12 titres · 48 min », les nombres venus du moteur (`octave.entityView`). */
import { useTranslation } from "react-i18next";
import type { OctaveEntityLength } from "@tentacle-tv/core/generated/octave/OctaveEntityLength";

export function useCountAndLength(count: number, length: OctaveEntityLength | null | undefined): string {
  const { t } = useTranslation("music");
  const parts = [t("count.tracks", { count })];
  if (length) parts.push(length.hours > 0 ? t("count.hoursMinutes", { hours: length.hours, minutes: length.minutes }) : t("count.minutes", { minutes: length.minutes }));
  return parts.join(" · ");
}
