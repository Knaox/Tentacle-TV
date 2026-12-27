/** Les mots d'une notification, que le moteur donne en clés et en nombres. */
import type { NotificationAgo } from "@tentacle-tv/core/generated/NotificationAgo";
import type { NotificationTitle } from "@tentacle-tv/core/generated/NotificationTitle";

type Say = (key: string, options?: Record<string, unknown>) => string;

export function titleText({ key, text, params }: NotificationTitle, t: Say): string {
  if (!key) return text ?? "";
  // Un paramètre peut être une clé à son tour : le statut d'un ticket.
  const said = Object.entries(params).map(([name, param]) => [name, "key" in param ? t(param.key) : param.text]);
  return t(key, Object.fromEntries(said));
}

/** « il y a 3 h », puis la date au-delà d'une semaine. */
export function agoText(ago: NotificationAgo, t: Say, locale: string): string {
  switch (ago.unit) {
    case "now": return t("notifications:justNow");
    case "minutes": return t("notifications:minutesAgo", { count: ago.count });
    case "hours": return t("notifications:hoursAgo", { count: ago.count });
    case "days": return t("notifications:daysAgo", { count: ago.count });
    case "date": return new Date(ago.at).toLocaleDateString(locale, { day: "numeric", month: "long", year: "numeric" });
  }
}
