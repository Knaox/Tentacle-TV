/**
 * L'avis de l'administrateur à montrer, un seul à la fois. Le moteur lit, choisit et écrit (`core/…/app_update/notices`) ; ici, ce
 * qu'il en a dit en dernier, relu quand la session change.
 */
import { useCallback, useEffect, useState } from "react";
import { askCore, useCoreEvent, useCoreSession, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { AdminNoticeGesture } from "@tentacle-tv/core/generated/appUpdate/AdminNoticeGesture";
import type { AdminNoticeId } from "@tentacle-tv/core/generated/appUpdate/AdminNoticeId";
import type { AdminNotices } from "@tentacle-tv/core/generated/appUpdate/AdminNotices";
import type { AppUpdateIntent } from "@tentacle-tv/core/generated/AppUpdateIntent";
import { MIN_SERVER_VERSION } from "@/hooks/useServerVersion";
import { useAppSession } from "@/session/useAppSession";

/**
 * Jamais sur un téléphone ni une tablette : « Nouveautés disponibles » invite à mettre à jour le SERVEUR, ce qui ne se fait pas d'ici.
 * Le tableau de bord, le web et le bureau le disent. (Damien, 28/12.)
 */
const NOT_HERE: AdminNoticeId[] = ["serverNews"];
const NOTHING_YET: AdminNotices = { notice: null, settled: false };

const SILENCE: AdminNotices = { notice: null, settled: true };

async function tell(intent: AppUpdateIntent): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "appUpdate", ...intent });
}

export function useAdminNotices(): AdminNotices & { act: (gesture: AdminNoticeGesture) => void } {
  const { mode } = useAppSession();
  // L'app connaît sa session avant le moteur : demandés trop tôt, les avis n'auraient eu personne à avertir.
  const session = useCoreSession();
  const who = session && `${session.serverUrl}|${session.userId}|${session.isAdmin}`;
  const [view, setView] = useState(NOTHING_YET);
  useCoreEvent("appUpdate", "notices", (event) => setView(event.view));
  useEffect(() => {
    if (who) void tell({ type: "noticesFollow", minServer: MIN_SERVER_VERSION, silent: NOT_HERE });
    else if (mode === null) setView(SILENCE);
    // Sans moteur, personne n'avertira : rien ne doit attendre derrière.
    else void whenCoreDoorSettled().then((door) => { if (!door) setView(SILENCE); });
  }, [who, mode]);
  const act = useCallback((gesture: AdminNoticeGesture) => void tell({ type: "noticeAct", gesture }), []);
  return { ...view, act };
}
