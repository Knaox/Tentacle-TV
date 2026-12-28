import { useEffect } from "react";
import { AppState } from "react-native";
import * as Notifications from "expo-notifications";
import { useServerCapability } from "@tentacle-tv/api-client";
import { useMarkReadMobile, useNotificationsMobile, useUnreadCountMobile } from "@/hooks/useNotificationsMobile";
import { getAppSession, onSessionChange } from "@/session/appSession";
import { leavePushes } from "@/services/pushNotifications";
import {
  forgetPresented,
  presentedEntries,
  reconcileWithSystem,
  registerNotificationCategory,
  rememberPresented,
  setAppBadge,
  withdrawPresented,
} from "./pushSync";
import { leaves, presentedEntryOf, presentedToWithdraw } from "./pushSyncRules";

const GONE_AFTER_MS = 1500;

/**
 * Le téléphone d'accord avec le serveur, dans les deux sens (capacité
 * `notifications.pushSync` : les push portent leur identifiant) :
 * - balayée dans le centre du système = lue : le filet, à chaque retour de
 *   l'app (iOS remonte aussi le balayage lui-même, `DISMISS_ACTION_IDENTIFIER`) ;
 * - lue dans l'app ou sur un autre appareil = retirée du centre de CE
 *   téléphone, dès que la liste du serveur le dit.
 * Quitté, le compte emporte ses notifications : le téléphone n'en reçoit plus.
 * La pastille de l'icône suit le nombre de non lues (purement local : sans
 * la capacité aussi).
 */
export function usePushSync(signedIn: boolean): void {
  const enabled = useServerCapability("notifications.pushSync") && signedIn;
  const markRead = useMarkReadMobile();
  const { data: list } = useNotificationsMobile();
  const { data: unread } = useUnreadCountMobile();
  const mark = markRead.mutate;

  useEffect(() => {
    if (!enabled) return;
    void registerNotificationCategory();
    const reconcile = () => {
      void reconcileWithSystem().then((ids) => { for (const id of ids) mark(id); });
    };
    reconcile();
    const appState = AppState.addEventListener("change", (state) => { if (state === "active") reconcile(); });
    // Reçue au premier plan : vue ici, même si elle quitte le centre avant le prochain relevé.
    const received = Notifications.addNotificationReceivedListener((n) => {
      const { notificationId } = presentedEntryOf(n);
      if (notificationId) void rememberPresented(notificationId);
    });
    return () => {
      appState.remove();
      received.remove();
    };
  }, [enabled, mark]);

  const unreadCount = unread?.count;
  useEffect(() => {
    if (!enabled) return;
    void presentedEntries().then((presented) =>
      (presented ? withdrawPresented(presentedToWithdraw({ presented, serverList: list, unreadCount })) : undefined));
  }, [enabled, list, unreadCount]);

  useEffect(() => {
    if (signedIn && unreadCount !== undefined) void setAppBadge(unreadCount);
  }, [signedIn, unreadCount]);

  // Déconnecté : les notifications de ce compte n'ont plus rien à faire sur ce téléphone.
  useEffect(() => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const off = onSessionChange(({ previous, session }) => {
      clearTimeout(timer);
      if (!leaves(previous, session)) return;
      // Entre deux comptes, il n'y a personne un court instant : ce n'est pas un départ.
      timer = setTimeout(() => {
        if (getAppSession().mode !== null) return;
        void forgetPresented();
        void leavePushes();
      }, GONE_AFTER_MS);
    });
    return () => { off(); clearTimeout(timer); };
  }, []);
}
