/**
 * Connexion rapide (mobile, S1205) — l'état du geste « Connecter un appareil » : les étapes sont pures
 * (`@tentacle-tv/api-client` › `lookupStep`, `decideStep`), ce crochet les enchaîne et garde la dernière. Une étape
 * en cours ignore un second scan (l'appareil photo lit le même QR plusieurs fois par seconde).
 */

import { useCallback, useRef, useState } from "react";
import { decideStep, lookupStep, quickConnectApproveApi, type QuickConnectApprovalStep } from "@tentacle-tv/api-client";
import type { QuickConnectTarget } from "@tentacle-tv/shared";
import { useServerUrl } from "@/providers/ServerUrlContext";

export interface QuickConnectApproval {
  step: QuickConnectApprovalStep;
  /** Un code lu (QR) ou tapé : ce que le serveur en sait. */
  submit: (target: QuickConnectTarget) => void;
  /** « Connecter » (`true`) ou « Ce n'est pas moi ». */
  decide: (approving: boolean) => void;
  /** Recommencer : viser un autre QR, saisir un autre code. */
  reset: () => void;
}

const IDLE: QuickConnectApprovalStep = { kind: "idle" };

export function useQuickConnectApproval(): QuickConnectApproval {
  const { serverUrl } = useServerUrl();
  const [step, setStep] = useState<QuickConnectApprovalStep>(IDLE);
  // La dernière étape lancée : une réponse d'une étape abandonnée (« Réessayer », écran quitté) ne s'affiche pas.
  const turn = useRef(0);
  const busy = step.kind === "looking" || step.kind === "deciding";

  const submit = useCallback(
    (target: QuickConnectTarget) => {
      if (busy || step.kind === "confirm" || step.kind === "approved") return;
      const mine = ++turn.current;
      setStep({ kind: "looking", target });
      void lookupStep(quickConnectApproveApi, target, serverUrl).then((next) => {
        if (turn.current === mine) setStep(next);
      });
    },
    [busy, serverUrl, step.kind],
  );

  const decide = useCallback(
    (approving: boolean) => {
      if (step.kind !== "confirm") return;
      const mine = ++turn.current;
      const { lookup, target } = step;
      setStep({ kind: "deciding", target, lookup, approving });
      void decideStep(quickConnectApproveApi, lookup, approving).then((next) => {
        if (turn.current === mine) setStep(next);
      });
    },
    [step],
  );

  const reset = useCallback(() => {
    turn.current += 1;
    setStep(IDLE);
  }, []);

  return { step, submit, decide, reset };
}
