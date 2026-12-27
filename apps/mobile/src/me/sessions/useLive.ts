/**
 * LES SÉANCES EN COURS et la main dessus. L'instantané se relit toutes les trois secondes TANT QUE la page est devant et
 * l'app au premier plan ; ailleurs, plus une demande. Une commande est suivie jusqu'à son effet : c'est l'instantané
 * suivant qui dit « fait », pas l'appui.
 */
import { useCallback, useEffect, useMemo, useRef } from "react";
import { AppState } from "react-native";
import { useIsFocused } from "@react-navigation/native";
import { useTranslation } from "react-i18next";
import { useCommandFeedback, useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";
import type { CommandKind, TargetState } from "@tentacle-tv/shared";
import type { AdminGroupCard } from "@tentacle-tv/core/generated/AdminGroupCard";
import type { AdminSessionAction } from "@tentacle-tv/core/generated/AdminSessionAction";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";

const EVERY_MS = 3_000;
const NO_TARGETS: ReadonlyMap<string, TargetState> = new Map();

export type Playstate = "Pause" | "Unpause" | "Stop";
export type Recipient = { kind: "session"; id: string; name: string } | { kind: "group"; id: string; toChat: boolean };
export interface Draft { header: string; text: string; timeoutMs: number | null }

const said = (text: string) => { haptic("success"); toast({ text }); };
const failed = (text: string) => { haptic("notice"); toast({ text, icon: "warning_circle-regular", duration: 4200 }); };

export function useLive() {
  const { t, i18n } = useTranslation("sessions");
  const page = useCoreQuery({ domain: "admin", type: "sessionsPage", locale: i18n.language } as const);
  const front = useIsFocused();
  const { reload } = page;
  const again = useRef(reload);
  again.current = reload;
  useEffect(() => {
    if (!front) return undefined;
    const timer = setInterval(() => { if (AppState.currentState === "active") void again.current(); }, EVERY_MS);
    return () => clearInterval(timer);
  }, [front]);

  const data = page.data;
  const targets = useMemo(() => (data ? new Map(data.targets) : NO_TARGETS), [data]);
  const names = useRef(new Map<string, string>());
  // Le nom se retient : une séance arrêtée a déjà quitté l'instantané quand on l'annonce.
  for (const card of data?.playing ?? []) names.current.set(card.id, card.userName);
  const confirmed = useCallback((id: string, command: CommandKind) => {
    if (command !== "Stop") return;
    const name = names.current.get(id);
    said(name ? t("stoppedWho", { name }) : t("stopped"));
  }, [t]);
  const { entries, begin, accept, fail } = useCommandFeedback(targets, confirmed);

  const { run } = useCoreGesture({ ask: (action: AdminSessionAction) => ({ domain: "admin", type: "sessionAction", action }) });

  const play = useCallback(async (sessionId: string, command: Playstate) => {
    haptic(command === "Stop" ? "destructive" : "tap");
    begin(sessionId, command);
    const answer = await run({ kind: "playstate", sessionId, command });
    if (answer.ok) accept(sessionId);
    else { fail(sessionId); failed(t("actionFailed")); }
    void again.current();
  }, [accept, begin, fail, run, t]);

  const stopRoom = useCallback(async ({ groupId }: AdminGroupCard) => {
    haptic("destructive");
    begin(groupId, "Stop");
    const answer = await run({ kind: "groupStop", groupId });
    if (!answer.ok) { fail(groupId); failed(t("actionFailed")); return; }
    const { delivered, total, dissolved } = answer.data;
    if (dissolved || delivered > 0) accept(groupId); else fail(groupId);
    if (dissolved) said(t("groupClosed", { count: delivered, delivered }));
    else (delivered > 0 ? said : failed)(t("stoppedGroup", { count: delivered, delivered, total }));
    void again.current();
  }, [accept, begin, fail, run, t]);

  /** Vrai : parti. Faux : la feuille garde le texte et le dit. */
  const write = useCallback(async (to: Recipient, { header, text, timeoutMs }: Draft): Promise<boolean> => {
    begin(to.id, "message");
    const answer = await run(to.kind === "session" ? { kind: "message", sessionId: to.id, header, text, timeoutMs } : { kind: "groupMessage", groupId: to.id, header, text, timeoutMs });
    if (!answer.ok) { fail(to.id); haptic("notice"); return false; }
    if (to.kind === "session") { accept(to.id); said(t("sentTo", { name: to.name })); return true; }
    const { delivered, total, viaChat } = answer.data;
    if (viaChat || delivered > 0) accept(to.id); else fail(to.id);
    if (viaChat) said(t("sentGroupChat", { count: delivered, delivered, total }));
    else (delivered > 0 ? said : failed)(t("sentGroup", { count: delivered, delivered, total }));
    return true;
  }, [accept, begin, fail, run, t]);

  return { page, entries, play, stopRoom, write };
}
