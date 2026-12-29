/**
 * L'avis de l'administrateur à montrer, un seul à la fois. Le moteur lit, choisit et écrit (`core/…/app_update/notices`) ; ici, ce
 * qu'il en a dit en dernier, relu quand la session change.
 */
import { useCallback, useEffect, useState } from "react";
import { askCore, useCoreEvent, whenCoreDoorSettled } from "@tentacle-tv/api-client";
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

async function tell(intent: AppUpdateIntent): Promise<boolean> {
  const door = await whenCoreDoorSettled();
  if (door) void askCore(door, { domain: "appUpdate", ...intent });
  return door !== null;
}

export function useAdminNotices(): AdminNotices & { act: (gesture: AdminNoticeGesture) => void } {
  const { mode, serverUrl, userId } = useAppSession();
  const [view, setView] = useState(NOTHING_YET);
  useCoreEvent("appUpdate", "notices", (event) => setView(event.view));
  useEffect(() => {
    // Sans moteur, personne n'avertira : rien ne doit attendre derrière.
    void tell({ type: "noticesFollow", minServer: MIN_SERVER_VERSION, silent: NOT_HERE }).then((alive) => { if (!alive) setView({ notice: null, settled: true }); });
  }, [mode, serverUrl, userId]);
  const act = useCallback((gesture: AdminNoticeGesture) => void tell({ type: "noticeAct", gesture }), []);
  return { ...view, act };
}
