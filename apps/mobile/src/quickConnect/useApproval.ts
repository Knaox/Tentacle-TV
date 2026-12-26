/**
 * L'appareil DÉJÀ CONNECTÉ : un code visé ou tapé, ce que le serveur sait de la demande, puis « Connecter » ou « Ce n'est
 * pas moi ». Le moteur dit tout ; ce crochet enchaîne et garde la dernière étape.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import type { RapidApproval } from "@tentacle-tv/core/generated/RapidApproval";
import type { RapidRequest } from "@tentacle-tv/core/generated/RapidRequest";
import { askSession } from "@/session/engineSession";
import { noteConnected } from "./justConnected";
import { approvalText, refusalText } from "./refusalWords";

export type ApprovalStep =
  /** On vise, ou on tape ; `said` : pourquoi le dernier code n'a pas abouti. */
  | { kind: "reading"; said: string | null }
  | { kind: "looking" }
  /** `said` : pourquoi la dernière réponse n'est pas partie ; la question reste posée. */
  | { kind: "asked"; request: RapidRequest; said: string | null; answering: "approve" | "deny" | null }
  /** `connected` : le nom de l'appareil (vide : le serveur ne le dit pas) ; `null` : refusé. */
  | { kind: "done"; connected: string | null };

const READING: ApprovalStep = { kind: "reading", said: null };

/** La demande n'existe plus : il faut un autre code. C'est le moteur qui le dit ; sinon, la question reste posée. */
export function isGone(said: { outcome: string }): boolean {
  return "gone" in said && said.gone === true;
}

/** « Connecter » ou « Ce n'est pas moi », dans les deux sens. Rend ce que le moteur en dit, ou son refus. */
export function useAnswer(): (requestId: string, gesture: "approve" | "deny") => Promise<RapidApproval | { outcome: "failed"; code: string }> {
  const { run } = useCoreGesture({
    ask: ({ requestId, gesture }: { requestId: string; gesture: "approve" | "deny" }) => ({ domain: "rapid", type: gesture, requestId }) as const,
  });
  return useCallback(async (requestId, gesture) => {
    const answer = await run({ requestId, gesture });
    if (gesture === "approve" && answer.ok && answer.data.outcome === "done") noteConnected();
    return answer.ok ? answer.data : { outcome: "failed", code: answer.code };
  }, [run]);
}

export function useApproval() {
  const { t } = useTranslation("quickConnect");
  const [step, setStep] = useState<ApprovalStep>(READING);
  const turn = useRef(0);
  const reading = useRef(true);
  reading.current = step.kind === "reading";
  const answer = useAnswer();
  useEffect(() => () => { turn.current += 1; }, []);

  const typed = useCallback(async (input: string) => {
    const mine = ++turn.current;
    setStep({ kind: "looking" });
    const found = await askSession({ domain: "rapid", type: "lookup", input });
    if (turn.current !== mine) return;
    if (!found.ok) setStep({ kind: "reading", said: refusalText(found.code, t) });
    else if (found.data.outcome === "found") setStep({ kind: "asked", request: found.data, said: null, answering: null });
    else setStep({ kind: "reading", said: found.data.outcome === "badCode" ? t("badCode") : refusalText(found.data.code, t) });
  }, [t]);

  /** Un QR code visé : le moteur dit ce que c'est, et rien ne part pour une invitation, on est déjà connecté. */
  const scanned = useCallback(async (text: string) => {
    if (!reading.current) return;
    const mine = ++turn.current;
    const scan = await askSession({ domain: "rapid", type: "scan", text });
    if (turn.current !== mine) return;
    if (!scan.ok) return setStep({ kind: "reading", said: refusalText(scan.code, t) });
    if (scan.data.outcome === "request") return typed(text);
    setStep({ kind: "reading", said: t(scan.data.outcome === "invite" ? "phone.inviteHere" : "notQuickConnectQr") });
  }, [t, typed]);

  const decide = useCallback(async (gesture: "approve" | "deny") => {
    if (step.kind !== "asked" || step.answering) return;
    const mine = ++turn.current;
    const { request } = step;
    setStep({ ...step, said: null, answering: gesture });
    const said = await answer(request.requestId, gesture);
    if (turn.current !== mine) return;
    if (said.outcome === "done") return setStep({ kind: "done", connected: gesture === "approve" ? said.deviceName ?? request.deviceName : null });
    const words = said.outcome === "failed" ? refusalText(said.code, t) : approvalText(said, t);
    setStep(isGone(said) ? { kind: "reading", said: words } : { kind: "asked", request, said: words, answering: null });
  }, [answer, step, t]);

  /** Viser ou taper un autre code. */
  const read = useCallback(() => { turn.current += 1; setStep(READING); }, []);

  return { step, scanned: (text: string) => void scanned(text), typed: (code: string) => void typed(code), decide: (gesture: "approve" | "deny") => void decide(gesture), read };
}
export type Approval = ReturnType<typeof useApproval>;
