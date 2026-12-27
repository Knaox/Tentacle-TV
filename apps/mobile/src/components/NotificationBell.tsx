import { useCallback, useState, type ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useFunctionHere, useNotificationsLive, useTentacleConfig } from "@tentacle-tv/api-client";
import { useAimNotifications, useUnreadCountMobile } from "@/hooks/useNotificationsMobile";
import { haptic } from "@/utils/haptics";
import { NotificationSheet } from "./notifications/NotificationSheet";

/** Ce qui ouvre le centre : la cloche de l'en-tête, la ligne de la colonne d'une tablette. */
export interface BellTrigger {
  open: () => void;
  /** Le doigt se pose : la liste se demande déjà. */
  aim: () => void;
  unread: number;
  /** « Notifications, 5 non lues ». */
  label: string;
}

/**
 * La cloche et son centre, une feuille de verre. La pastille dit les non lues, à l'instant où une notification s'écrit. Sans
 * serveur Tentacle (session en direct), elle n'existe pas.
 */
export function NotificationBell({ children }: { children: (trigger: BellTrigger) => ReactNode }) {
  const { t } = useTranslation("notifications");
  const [visible, setVisible] = useState(false);
  const unread = useUnreadCountMobile().data?.count ?? 0;
  const aim = useAimNotifications();
  // Les notifications viennent du moteur ; ce fil-ci tient encore les tickets à jour, tant que leurs écrans ne sont pas refaits.
  const { storage } = useTentacleConfig();
  useNotificationsLive({ token: storage.getItem("tentacle_token") });
  const here = useFunctionHere("notifications.inbox");
  const open = useCallback(() => { haptic("tap"); setVisible(true); }, []);
  const close = useCallback(() => setVisible(false), []);
  if (!here) return null;
  return (
    <>
      {children({ open, aim, unread, label: unread > 0 ? `${t("title")}, ${t("unreadCount", { count: unread })}` : t("title") })}
      <NotificationSheet visible={visible} onClose={close} />
    </>
  );
}
