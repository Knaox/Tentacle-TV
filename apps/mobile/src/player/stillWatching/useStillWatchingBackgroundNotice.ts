import { useEffect, useRef } from "react";
import * as Notifications from "expo-notifications";
import { useTranslation } from "react-i18next";
import type { PlayerReminder } from "@tentacle-tv/core/generated/PlayerReminder";
import { hasNotificationPermission } from "@/services/pushNotifications";
import { STILL_WATCHING_NOTICE_TYPE } from "./backgroundNotice";

/**
 * « Vous regardez encore ? » quand personne ne voit l'écran (app derrière, image dans l'image d'iOS, téléphone posé) : le
 * moteur dit quoi rappeler (`screen.reminder`), une notification locale le porte. Elle part dès que l'app revient ou qu'on
 * répond. Jamais une demande de permission en pleine lecture : sans permission, rien.
 */
export function useStillWatchingBackgroundNotice(reminder: PlayerReminder | null): void {
  const { t } = useTranslation("player");
  const posted = useRef<string | null>(null);
  const kind = reminder?.kind ?? null;
  const seconds = reminder?.kind === "ask" ? reminder.seconds : 0;

  useEffect(() => {
    let cancelled = false;
    const previous = posted.current;
    posted.current = null;
    if (previous) void Notifications.dismissNotificationAsync(previous).catch(() => {});
    if (!kind) return;
    void (async () => {
      if (!(await hasNotificationPermission().catch(() => false)) || cancelled) return;
      const id = await Notifications.scheduleNotificationAsync({
        content: kind === "ask"
          ? { title: t("stillWatching.title"), body: t("stillWatching.countdown", { count: seconds }), data: { type: STILL_WATCHING_NOTICE_TYPE } }
          : { title: t("stillWatching.pausedTitle"), body: t("stillWatching.pausedBody"), data: { type: STILL_WATCHING_NOTICE_TYPE } },
        trigger: null,
      }).catch(() => null);
      if (cancelled && id) void Notifications.dismissNotificationAsync(id).catch(() => {});
      else posted.current = id;
    })();
    return () => {
      cancelled = true;
    };
  }, [kind, seconds, t]);

  // Le lecteur se ferme : la notification part avec lui.
  useEffect(() => () => {
    if (posted.current) void Notifications.dismissNotificationAsync(posted.current).catch(() => {});
  }, []);
}
