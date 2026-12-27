/** Ce que l'app fait du centre rendu par le moteur (`community.notificationsCenter`) : le mettre en lignes, montrer un geste. Pur. */
import type { NotificationCenter } from "@tentacle-tv/core/generated/NotificationCenter";
import type { NotificationPeriod } from "@tentacle-tv/core/generated/NotificationPeriod";
import type { NotificationRow } from "@tentacle-tv/core/generated/NotificationRow";

/** Une ligne de la liste : le nom d'une période, ou une notification. */
export type CenterLine = { key: string; period: NotificationPeriod } | { key: string; row: NotificationRow };

export const linesOf = (center: NotificationCenter): CenterLine[] =>
  center.groups.flatMap(({ period, rows }) => [{ key: period, period }, ...rows.map((row) => ({ key: row.id, row }))]);

export const countOf = (center: NotificationCenter) => center.groups.reduce((sum, { rows }) => sum + rows.length, 0);

/** Le titre dont elle parle, s'il est sur le serveur : son affiche dit tout avant le texte. */
export function pictureIdOf({ type, refId, target }: Pick<NotificationRow, "type" | "refId" | "target">): string | null {
  const aim = target as { kind?: string; itemId?: string } | null;
  if (aim?.kind === "item" && aim.itemId) return aim.itemId;
  return type === "library_added" ? refId : null;
}

/** Change les lignes d'un centre, et ce qui en dépend : une période vide s'en va, le compte ne descend pas sous zéro. */
export function rearranged(center: NotificationCenter, change: (row: NotificationRow) => NotificationRow | null): NotificationCenter {
  let read = 0;
  const groups = center.groups.flatMap((group) => {
    const rows = group.rows.flatMap((row) => {
      const next = change(row);
      if (!row.read && (next === null || next.read)) read += 1;
      return next ? [next] : [];
    });
    return rows.length > 0 ? [{ ...group, rows }] : [];
  });
  return { ...center, groups, unreadCount: Math.max(0, center.unreadCount - read), empty: groups.length === 0 };
}

export const asRead = (row: NotificationRow): NotificationRow => (row.read ? row : { ...row, read: true });
