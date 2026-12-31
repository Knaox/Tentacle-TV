/**
 * LES NOTIFICATIONS du compte, par le moteur : la liste, le compte des non lues, les gestes. Il dit lui-même quand elles ont
 * changé (une ligne écrite par le serveur, un autre appareil) ; ici, ce que l'app demande et ce qui se voit tout de suite.
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCorePrefetch, useCoreQuery, useFunctionHere, type CoreCache } from "@tentacle-tv/api-client";
import type { NotificationRow } from "@tentacle-tv/core/generated/NotificationRow";
import { useViewLanguage } from "@/extensionViews/view/client";
import { toast } from "@/kit/shell";
import { asRead, rearranged } from "@/components/notifications/centerRules";

/** Ce que montre le centre à l'ouverture, et ce qu'il ajoute en défilant. */
export const CENTER_STEP = 30;

const UNREAD = { domain: "community", type: "notificationsUnread" } as const;

export const centerIntent = (limit: number, unreadOnly: boolean, lang: string) => ({
  domain: "community", type: "notificationsCenter", limit, unreadOnly, finePeriods: true, handheld: lang,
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

export function useNotificationCenterData(limit: number, unreadOnly: boolean, open: boolean) {
  const here = useInbox();
  const lang = useViewLanguage();
  const intent = useMemo(() => (here ? centerIntent(limit, unreadOnly, lang) : null), [here, limit, unreadOnly, lang]);
  return useCoreQuery(intent, { enabled: open });
}

/** Le doigt se pose sur la cloche : le centre s'ouvre sur sa liste. */
export function useAimNotifications(): () => void {
  const prefetch = useCorePrefetch();
  const lang = useViewLanguage();
  return useCallback(() => { void prefetch(centerIntent(CENTER_STEP, false, lang)); }, [prefetch, lang]);
}

/** `ids` absent : toutes. */
type Picked = string[] | null;

/** Les gestes du centre : chacun se voit tout de suite et se défait s'il est refusé. */
export function useNotificationGestures(limit: number) {
  const { t } = useTranslation("titleMobile");
  const lang = useViewLanguage();
  const refused = useCallback(() => toast({ text: t("gestureFailed"), icon: "warning_circle-bold" }), [t]);
  const show = (cache: CoreCache, ids: Picked, change: (row: NotificationRow) => NotificationRow | null) => {
    const mine = (row: NotificationRow) => ids === null || ids.includes(row.id);
    const known = cache.read(centerIntent(limit, false, lang)) ?? cache.read(centerIntent(limit, true, lang));
    const unread = known?.groups.flatMap(({ rows }) => rows).filter((row) => !row.read && mine(row)).length ?? 0;
    cache.patch(centerIntent(limit, false, lang), (center) => rearranged(center, (row) => (mine(row) ? change(row) : row)));
    // « Non lues » ne garde que celles qui le sont encore.
    cache.patch(centerIntent(limit, true, lang), (center) => rearranged(center, (row) => {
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
