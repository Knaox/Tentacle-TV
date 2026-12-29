import { useCallback, useRef } from "react";
import { useRouter } from "expo-router";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { NotificationTap } from "@tentacle-tv/core/generated/NotificationTap";
import type { NotificationTapFrom } from "@tentacle-tv/core/generated/NotificationTapFrom";
import { useViewLanguage } from "@/extensionViews/view/client";
import { openFamilyPoster } from "@/family/familyPosterStore";
import { closeSheets } from "@/kit/shell";
import { openNotificationRoute } from "@/utils/openNotificationRoute";

/** Ce qu'une notification apporte : une ligne du centre, ou les données d'une push (le moteur les lit, il ne les croit pas). */
export interface OpenableNotification {
  id?: string;
  type?: string;
  refId?: string | null;
  target?: unknown;
  /** « Prêt à regarder hors ligne » d'un seul titre : lequel. */
  itemId?: unknown;
}

/** Sans moteur, une push ouvre au moins l'accueil : l'app vient de s'ouvrir, il faut bien un écran. */
const HOME: NotificationTap = { kind: "route", route: "/(tabs)" };

/**
 * OUVRIR UNE NOTIFICATION, d'où qu'elle vienne : la cloche, ou une push (app ouverte, derrière, ou lancée par elle). Le moteur dit
 * où elle mène (`extensions.notificationTap`), l'app y va. Un appui répété sur la même pendant qu'elle se résout ne navigue
 * qu'une fois.
 */
export function useOpenNotification(): (n: OpenableNotification, from: NotificationTapFrom) => Promise<void> {
  const router = useRouter();
  const lang = useViewLanguage();
  const pending = useRef<string | null>(null);
  return useCallback(async ({ id, type, refId, target, itemId }, from) => {
    const key = id ?? null;
    if (key && pending.current === key) return;
    pending.current = key;
    try {
      const door = await whenCoreDoorSettled();
      const answer = door ? await askCore(door, { domain: "extensions", type: "notificationTap", kind: type ?? "", refId: refId ?? null, target: target ?? null, itemId: itemId ?? null, from, lang }) : null;
      const to = answer?.ok ? answer.data : from === "push" && type ? HOME : null;
      if (!to || to.kind === "nowhere") return;
      // Une feuille ouverte resterait par-dessus la page qui arrive.
      closeSheets();
      if (to.kind === "familyPoster") openFamilyPoster(router, to.invitationId);
      else openNotificationRoute(router, to.route);
    } finally {
      if (pending.current === key) pending.current = null;
    }
  }, [router, lang]);
}
