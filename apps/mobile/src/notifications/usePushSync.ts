import { useCallback, useEffect, useRef } from "react";
import { AppState } from "react-native";
import * as Notifications from "expo-notifications";
import { askOrRefuse, useCoreEvent, useCoreFeature } from "@tentacle-tv/api-client";
import { leavePushes } from "@/services/pushNotifications";
import { presentedPushes, registerNotificationCategory, serverIdOf, setAppBadge, withdrawPushes } from "./pushCentre";

/** Plusieurs annonces d'affilée ne valent qu'un accord. */
const SETTLE_MS = 400;

/**
 * Le téléphone d'accord avec le serveur, dans les deux sens : balayée dans le centre du système = lue ; lue dans l'app ou
 * ailleurs = retirée du centre de CE téléphone ; la pastille suit. Le moteur en décide (`community/push_sync.rs`) ; ici, on lui
 * dit ce que le système montre, à l'ouverture, au retour de l'app, et quand les notifications du compte ont bougé.
 */
export function usePushSync(signedIn: boolean): void {
  // Le serveur dit ce qu'il sait faire après l'ouverture : l'accord se refait alors.
  const served = useCoreFeature("community.pushSync");
  const agree = useCallback(async (returning: boolean) => {
    try {
      const { withdraw, badge } = await askOrRefuse({ domain: "community", type: "pushSync", presented: await presentedPushes(), returning });
      await withdrawPushes(withdraw);
      if (badge !== null) await setAppBadge(badge);
    } catch {
      // Sans moteur ou sans séance : rien ne bouge, le prochain retour refera.
    }
  }, []);

  useEffect(() => {
    if (!signedIn) return undefined;
    if (served) void registerNotificationCategory();
    void agree(true);
    const appState = AppState.addEventListener("change", (state) => { if (state === "active") void agree(true); });
    // Reçue au premier plan : vue ici, même si elle quitte le centre avant le prochain accord.
    const received = Notifications.addNotificationReceivedListener((n) => {
      const notificationId = serverIdOf(n);
      if (notificationId) void askOrRefuse({ domain: "community", type: "pushReceived", notificationId }).catch(() => undefined);
    });
    return () => { appState.remove(); received.remove(); };
  }, [signedIn, served, agree]);

  const soon = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(soon.current), []);
  useCoreEvent("freshness", "stale", ({ about }) => {
    // App derrière : le retour refait l'accord.
    if (!signedIn || AppState.currentState !== "active" || !about.includes("notifications")) return;
    clearTimeout(soon.current);
    soon.current = setTimeout(() => void agree(false), SETTLE_MS);
  });

  // Plus personne ici : les notifications du compte quitté n'ont plus rien à faire sur ce téléphone.
  useCoreEvent("community", "pushesLeft", () => void leavePushes());
}
