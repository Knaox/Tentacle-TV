/**
 * LES SÉANCES EN COURS et la main dessus. Le moteur relit l'instantané TANT QUE la page est devant et l'app au premier plan, et
 * suit chaque commande jusqu'à son effet (`core/…/admin/live`) ; ici, ce qu'il en a dit en dernier.
 */
import { useCallback, useEffect, useMemo, useState } from "react";
import { useIsFocused } from "@react-navigation/native";
import { useTranslation } from "react-i18next";
import { askCore, useCoreEvent, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { AdminLiveIntent } from "@tentacle-tv/core/generated/AdminLiveIntent";
import type { AdminSessionAction } from "@tentacle-tv/core/generated/AdminSessionAction";
import type { LiveTarget } from "@tentacle-tv/core/generated/LiveTarget";
import type { LiveView } from "@tentacle-tv/core/generated/LiveView";
import { useAppInFront } from "@/core/appInFront";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { useSay } from "@/utils/said";

export type Playstate = "Pause" | "Unpause" | "Stop";
export type Recipient = { kind: "session"; id: string; name: string } | { kind: "group"; id: string; toChat: boolean };
export interface Draft { header: string; text: string; timeoutMs: number | null }

async function tell(intent: AdminLiveIntent): Promise<void> {
  const door = await whenCoreDoorSettled();
  if (door) await askCore(door, { domain: "admin", ...intent });
}

const said = (text: string, good: boolean) => {
  haptic(good ? "success" : "notice");
  toast(good ? { text } : { text, icon: "warning_circle-regular", duration: 4200 });
};

export function useLive() {
  const { t, i18n } = useTranslation("sessions");
  const { say } = useSay();
  const [view, setView] = useState<LiveView | null>(null);
  useCoreEvent("admin", "live", (event) => setView(event.view));
  useCoreEvent("admin", "liveSaid", (event) => said(say(event.said), true));

  const locale = i18n.language;
  const focused = useIsFocused();
  const front = useAppInFront() && focused;
  const follow = useCallback(() => tell({ type: "liveFollow", locale }), [locale]);
  useEffect(() => {
    if (!front) return undefined;
    void follow();
    return () => void tell({ type: "liveLeave" });
  }, [front, follow]);

  const act = useCallback(async (action: AdminSessionAction): Promise<boolean> => {
    const door = await whenCoreDoorSettled();
    const answer = door ? await askCore(door, { domain: "admin", type: "liveAct", action }) : null;
    if (!answer?.ok) {
      said(t("actionFailed"), false);
      return false;
    }
    if (answer.data.said) said(say(answer.data.said), answer.data.good);
    return answer.data.sent;
  }, [say, t]);

  const play = useCallback((sessionId: string, command: Playstate) => {
    haptic(command === "Stop" ? "destructive" : "tap");
    void act({ kind: "playstate", sessionId, command });
  }, [act]);
  const stopRoom = useCallback((groupId: string) => {
    haptic("destructive");
    void act({ kind: "groupStop", groupId });
  }, [act]);
  /** Vrai : parti. Faux : la feuille garde le texte et le dit. */
  const write = useCallback(async (to: Recipient, draft: Draft): Promise<boolean> => {
    const sent = await act(to.kind === "session" ? { kind: "message", sessionId: to.id, ...draft } : { kind: "groupMessage", groupId: to.id, ...draft });
    if (!sent) haptic("notice");
    return sent;
  }, [act]);

  const targets = useMemo<ReadonlyMap<string, LiveTarget>>(() => new Map(view?.targets.map((target) => [target.id, target])), [view]);
  return { page: view?.page ?? undefined, refused: view?.refused ?? false, limits: view?.limits, targets, again: follow, play, stopRoom, write };
}
