/**
 * LES NOTIFICATIONS du compte, par le moteur : la liste, le compte des non lues, les gestes. Il dit lui-même quand elles ont
 * changé (une ligne écrite par le serveur, un autre appareil) ; ici, ce que l'app demande et ce qui se voit tout de suite.
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCorePrefetch, useCoreQuery, useFunctionHere, type AppNotification, type CoreCache } from "@tentacle-tv/api-client";
import type { NotificationRow } from "@tentacle-tv/core/generated/NotificationRow";
import { toast } from "@/kit/shell";
import { insist } from "@/notifications/insist";
import { asRead, rearranged } from "@/components/notifications/centerRules";

/** Ce que montre le centre à l'ouverture, et ce qu'il ajoute en défilant. */
export const CENTER_STEP = 30;

const UNREAD = { domain: "community", type: "notificationsUnread" } as const;
const LATEST = { domain: "community", type: "notificationsList", limit: 20 } as const;

export const centerIntent = (limit: number, unreadOnly: boolean) => ({
  domain: "community", type: "notificationsCenter", limit, unreadOnly, finePeriods: true,
  // Le jour d'une notification est celui du téléphone : à l'est de Greenwich, un décalage positif.
  tzOffsetMinutes: -new Date().getTimezoneOffset(),
}) as const;

/** Une session en direct n'a pas de cloche : rien ne se demande. */
const useInbox = () => useFunctionHere("notifications.inbox");

export function useUnreadCountMobile() {
  const { data: count, reload } = useCoreQuery(useInbox() ? UNREAD : null);
  const data = useMemo(() => (count === undefined ? undefined : { count }), [count]);
  return { data, reload };
}

/** Les dernières, brutes : l'accord avec le centre du système (`notifications/usePushSync`). */
export function useNotificationsMobile(): { data: AppNotification[] | undefined } {
  const { data } = useCoreQuery(useInbox() ? LATEST : null);
  return { data: data as AppNotification[] | undefined };
}

export function useNotificationCenterData(limit: number, unreadOnly: boolean, open: boolean) {
  const here = useInbox();
  const intent = useMemo(() => (here ? centerIntent(limit, unreadOnly) : null), [here, limit, unreadOnly]);
  return useCoreQuery(intent, { enabled: open });
}

/** Le doigt se pose sur la cloche : le centre s'ouvre sur sa liste. */
export function useAimNotifications(): () => void {
  const prefetch = useCorePrefetch();
  return useCallback(() => { void prefetch(centerIntent(CENTER_STEP, false)); }, [prefetch]);
}

/** `ids` absent : toutes. */
type Picked = string[] | null;

/** Les gestes du centre : chacun se voit tout de suite et se défait s'il est refusé. */
export function useNotificationGestures(limit: number) {
  const { t } = useTranslation("titleMobile");
  const refused = useCallback(() => toast({ text: t("gestureFailed"), icon: "warning_circle-bold" }), [t]);
  const show = (cache: CoreCache, ids: Picked, change: (row: NotificationRow) => NotificationRow | null) => {
    const mine = (row: NotificationRow) => ids === null || ids.includes(row.id);
    const known = cache.read(centerIntent(limit, false)) ?? cache.read(centerIntent(limit, true));
    const unread = known?.groups.flatMap(({ rows }) => rows).filter((row) => !row.read && mine(row)).length ?? 0;
    cache.patch(centerIntent(limit, false), (center) => rearranged(center, (row) => (mine(row) ? change(row) : row)));
    // « Non lues » ne garde que celles qui le sont encore.
    cache.patch(centerIntent(limit, true), (center) => rearranged(center, (row) => {
      const next = mine(row) ? change(row) : row;
      return next?.read ? null : next;
    }));
    cache.patch(UNREAD, (count) => (ids === null ? 0 : Math.max(0, count - unread)));
  };
  const read = useCoreGesture({
    ask: (id: string | null) => ({ domain: "community", type: "notificationsRead", ...(id === null ? {} : { id }) }) as const,
    show: (id, cache) => show(cache, id === null ? null : [id], asRead),
    refused,
  });
  const remove = useCoreGesture({
    ask: (ids: Picked) => ({ domain: "community", type: "notificationsDelete", ...(ids === null ? {} : { ids }) }) as const,
    show: (ids, cache) => show(cache, ids, () => null),
    refused,
  });
  return { read: read.run, remove: remove.run };
}

/** Marquer lue hors du centre : une notification du système touchée ou balayée. Elle a pu LANCER l'app : l'ordre attend la séance. */
export function useMarkReadMobile(): { mutate: (id: string) => void } {
  const { run } = useCoreGesture({ ask: (id: string) => ({ domain: "community", type: "notificationsRead", id }) as const });
  return useMemo(() => ({ mutate: (id: string) => { void insist(() => run(id)); } }), [run]);
}
