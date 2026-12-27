import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { notificationHasDestination, notificationNeedsPlugins, type AppNotification } from "@tentacle-tv/api-client";
import type { NotificationCenter } from "@tentacle-tv/core/generated/NotificationCenter";
import type { NotificationRow } from "@tentacle-tv/core/generated/NotificationRow";
import { CENTER_STEP, useNotificationCenterData, useNotificationGestures, useUnreadCountMobile } from "@/hooks/useNotificationsMobile";
import { toNotifPluginMeta, useActivePlugins } from "@/hooks/useActivePlugins";
import { useOpenNotification } from "@/notifications/useOpenNotification";
import { countOf, linesOf, rearranged } from "./centerRules";

export type NotificationFilter = "all" | "unread";
/** Les champs que lit la règle d'ouverture (`openNotification`) : la ligne du moteur les porte tous. */
const asNotification = (row: NotificationRow) => row as unknown as AppNotification;

/**
 * L'état et les gestes du centre, à part de son dessin. Refermé, il oublie sa sélection, revient sur « Tout » et à ses
 * premières lignes ; rouvert, il se relit aussitôt, et la cloche avec lui : le serveur retire de lui-même les trop vieilles.
 */
export function useNotificationCenter({ open, onLeave }: { open: boolean; onLeave: () => void }) {
  const [filter, setFilter] = useState<NotificationFilter>("all");
  const [limit, setLimit] = useState(CENTER_STEP);
  /** `null` : on ne choisit pas. */
  const [picked, setPicked] = useState<ReadonlySet<string> | null>(null);
  const all = useNotificationCenterData(limit, false, open);
  const unread = useNotificationCenterData(limit, true, open && filter === "unread");
  const { read, remove } = useNotificationGestures(limit);
  const { data: plugins } = useActivePlugins();
  const pluginMeta = useMemo(() => toNotifPluginMeta(plugins ?? []), [plugins]);
  const openNotification = useOpenNotification();

  // Une demande plus longue arrive : la liste d'avant reste en place, elle s'allonge ensuite.
  const last = useRef<NotificationCenter | undefined>(undefined);
  if (all.data) last.current = all.data;
  const whole = all.data ?? last.current;
  const center = useMemo(() => {
    if (filter === "all" || !whole) return whole;
    // Les non lues déjà connues se montrent tout de suite ; le moteur descend chercher les autres.
    return unread.data ?? rearranged(whole, (row) => (row.read ? null : row));
  }, [filter, whole, unread.data]);
  const asked = filter === "all" ? all : unread;

  const lines = useMemo(() => (center ? linesOf(center) : []), [center]);
  const shown = center ? countOf(center) : 0;
  const hasMore = asked.data !== undefined && countOf(asked.data) >= limit;
  const more = useCallback(() => { if (hasMore) setLimit((now) => now + CENTER_STEP); }, [hasMore]);

  const { reload: reloadList } = all;
  const { reload: recount } = useUnreadCountMobile();
  const reload = useCallback(() => Promise.all([reloadList(), recount()]), [reloadList, recount]);
  const again = useRef(reload);
  again.current = reload;
  useEffect(() => {
    if (open) { void again.current(); return; }
    setFilter("all");
    setLimit(CENTER_STEP);
    setPicked(null);
  }, [open]);

  const toggle = useCallback((id: string) => setPicked((was) => {
    const next = new Set(was);
    if (!next.delete(id)) next.add(id);
    return next;
  }), []);
  const pickAll = useCallback(() => setPicked((was) => (
    was?.size === shown ? new Set() : new Set(lines.flatMap((line) => ("row" in line ? [line.row.id] : [])))
  )), [lines, shown]);

  const leads = useCallback((row: NotificationRow) => notificationHasDestination(asNotification(row), "mobile", pluginMeta), [pluginMeta]);
  const openOne = useCallback((row: NotificationRow) => {
    const one = asNotification(row);
    if (!row.read) void read(row.id);
    // Sans destination, elle se marque lue et le centre reste. Extensions pas encore lues : on ne sait pas, l'ouverture les lira.
    if (!leads(row) && one.target?.kind !== "title" && (plugins || !notificationNeedsPlugins(one))) return;
    onLeave();
    void openNotification(one, "center");
  }, [read, leads, plugins, onLeave, openNotification]);

  return {
    center, lines, shown, filter, setFilter, more, picked, toggle, pickAll, leads, openOne,
    unreadCount: whole?.unreadCount ?? 0,
    failure: center ? null : asked.code,
    loadingMore: center !== undefined && asked.data === undefined && asked.code === null,
    reload,
    pick: useCallback((id?: string) => setPicked(new Set(id ? [id] : [])), []),
    unpick: useCallback(() => setPicked(null), []),
    markRead: useCallback((id: string) => { void read(id); }, [read]),
    markAll: useCallback(() => { void read(null); }, [read]),
    remove: useCallback((ids: string[] | null) => { void remove(ids); }, [remove]),
  };
}
