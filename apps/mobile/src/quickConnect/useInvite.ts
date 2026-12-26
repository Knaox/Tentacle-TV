/**
 * MONTRER un code qu'un appareil neuf lira (`rapid/invite`), puis dire si c'est le bon. Le code ne sert qu'une fois ; la
 * feuille fermée, il ne vaut plus rien.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreEvent } from "@tentacle-tv/api-client";
import type { RapidInvite } from "@tentacle-tv/core/generated/RapidInvite";
import type { RapidRequest } from "@tentacle-tv/core/generated/RapidRequest";
import { askSession } from "@/session/engineSession";
import { approvalText, refusalText } from "./refusalWords";
import { isGone, useAnswer } from "./useApproval";

export type InviteStep =
  | { kind: "opening" }
  | { kind: "shown"; invite: RapidInvite; until: number }
  | { kind: "asked"; request: RapidRequest; said: string | null; answering: "approve" | "deny" | null }
  /** Il n'y a plus de code : ce qui s'est passé, et ce qu'on peut faire. */
  | { kind: "over"; said: string; hint: string | null }
  | { kind: "done"; connected: string | null };

export function useInvite() {
  const { t } = useTranslation("quickConnect");
  const [step, setStep] = useState<InviteStep>({ kind: "opening" });
  const turn = useRef(0);
  const answer = useAnswer();

  const open = useCallback(async () => {
    const mine = ++turn.current;
    setStep({ kind: "opening" });
    const invite = await askSession({ domain: "rapid", type: "invite" });
    if (turn.current !== mine) return;
    if (!invite.ok) setStep({ kind: "over", said: refusalText(invite.code, t), hint: null });
    else if (invite.data.outcome === "refused") setStep({ kind: "over", said: refusalText(invite.data.code, t), hint: null });
    else setStep({ kind: "shown", invite: invite.data, until: Date.now() + invite.data.expiresIn * 1_000 });
  }, [t]);

  useEffect(() => {
    void open();
    return () => {
      turn.current += 1;
      void askSession({ domain: "rapid", type: "inviteCancel" });
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps -- un code à l'ouverture ; changer de langue n'en demande pas un autre
  }, []);

  const waitedTooLong = (): InviteStep => ({ kind: "over", said: t("invite.gone"), hint: t("invite.goneHint") });

  useCoreEvent("rapid", "asked", ({ request }) => {
    setStep((now) => (now.kind === "shown" ? { kind: "asked", request, said: null, answering: null } : now));
  });
  useCoreEvent("rapid", "inviteEnded", () => {
    setStep((now) => {
      if (now.kind === "shown") return { kind: "over", said: t("invite.expired"), hint: t("invite.expiredHint") };
      return now.kind === "asked" ? waitedTooLong() : now;
    });
  });

  const decide = async (gesture: "approve" | "deny") => {
    if (step.kind !== "asked" || step.answering) return;
    const mine = ++turn.current;
    const { request } = step;
    setStep({ ...step, said: null, answering: gesture });
    const said = await answer(request.requestId, gesture);
    if (turn.current !== mine) return;
    if (said.outcome === "done") return setStep({ kind: "done", connected: gesture === "approve" ? said.deviceName ?? request.deviceName : null });
    if (isGone(said)) return setStep(waitedTooLong());
    setStep({ kind: "asked", request, said: said.outcome === "failed" ? refusalText(said.code, t) : approvalText(said, t), answering: null });
  };

  return { step, open: () => void open(), decide: (gesture: "approve" | "deny") => void decide(gesture) };
}
