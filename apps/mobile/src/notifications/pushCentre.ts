import * as Notifications from "expo-notifications";
import { Platform } from "react-native";
import type { PresentedPush } from "@tentacle-tv/core/generated/PresentedPush";

/**
 * LE CENTRE DE NOTIFICATIONS DU SYSTÈME, par expo-notifications : dire au moteur ce qu'il montre, faire ce que le moteur répond
 * (`community.pushSync`). Aucune règle ici.
 */

/** La catégorie que le serveur pose sur les push de la cloche : elle traverse Apple, elle ne se renomme pas. */
const CATEGORY = "tentacle.notification";
/** iOS : la réponse d'une notification balayée (catégorie à `customDismissAction`). */
export const DISMISS_ACTION_IDENTIFIER = "com.apple.UNNotificationDismissActionIdentifier";

/**
 * iOS : la catégorie des push de la cloche, avec `customDismissAction` — un balayage dans le centre du système remonte à l'app
 * comme une réponse. Android n'a pas d'équivalent dans expo-notifications : le filet du moteur, au retour de l'app, y suffit.
 */
export async function registerNotificationCategory(): Promise<void> {
  if (Platform.OS !== "ios") return;
  await Notifications.setNotificationCategoryAsync(CATEGORY, [], { customDismissAction: true }).catch(() => null);
}

/** L'identifiant de cette notification sur le serveur, si elle en porte un. */
export function serverIdOf(n: { request: { content: { data?: unknown } } }): string | null {
  const data = n.request.content.data as Record<string, unknown> | null | undefined;
  return typeof data?.notificationId === "string" && data.notificationId !== "" ? data.notificationId : null;
}

/** `null` : le système n'a pas répondu. Ce n'est pas un centre vide. */
export async function presentedPushes(): Promise<PresentedPush[] | null> {
  const list = await Notifications.getPresentedNotificationsAsync().catch(() => null);
  return list ? list.map((n) => ({ requestId: n.request.identifier, notificationId: serverIdOf(n) })) : null;
}

export async function withdrawPushes(requestIds: readonly string[]): Promise<void> {
  await Promise.all(requestIds.map((id) => Notifications.dismissNotificationAsync(id).catch(() => undefined)));
}

/** La pastille de l'icône. */
export async function setAppBadge(count: number): Promise<void> {
  await Notifications.setBadgeCountAsync(Math.max(0, count)).catch(() => false);
}
