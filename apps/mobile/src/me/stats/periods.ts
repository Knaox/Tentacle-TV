/** Les fenêtres que la route des statistiques connaît. ⚠️ Ces noms traversent : le serveur et les liens les lisent. */
export const PERIODS = ["30d", "year", "all"] as const;
export type Period = (typeof PERIODS)[number];

export const periodOf = (raw: unknown): Period => PERIODS.find((one) => one === raw) ?? "all";

/** Le nom du fuseau de l'appareil : les jours et les heures des statistiques sont les siens. */
export function deviceTimeZone(now = new Date()): string {
  try {
    const zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
    if (zone) return zone;
  } catch {
    // Pas d'`Intl` : le décalage du jour, à une heure près l'autre moitié de l'année.
  }
  const hours = now.getTimezoneOffset() / 60;
  // Le signe des « Etc/GMT » est inversé : UTC+2 s'écrit « Etc/GMT-2 ».
  return hours === 0 || !Number.isInteger(hours) ? "UTC" : `Etc/GMT${hours > 0 ? "+" : "-"}${Math.abs(hours)}`;
}
