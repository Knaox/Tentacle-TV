import { useEffect, useRef, useState } from "react";
import { useReducedMotion } from "react-native-reanimated";
import { MOTION_ENABLED } from "../../motion/motion";
import { FOCUS_SCALES } from "../../render/focusScale";
import type { PairingStep } from "./pairingTypes";

/**
 * LE PASSAGE DE RELAIS, quand le téléphone a dit oui (Apple TV) : la feuille que
 * tient la mascotte se retourne sur le portrait du compte (`turn`), puis
 * « Bonsoir … » se pose par-dessus pendant que ce portrait prend sa place
 * (`fly`) ; alors seulement, l'écran du code s'en va. Partout ailleurs — un mot
 * de passe, Android TV, animations réduites —, l'étape suivante est là d'emblée.
 */
const TURN_MS = 820;
const FLY_MS = 640;

type CodeStep = Extract<PairingStep, { kind: "relayCode" | "serverCode" }>;
type SuccessStep = Extract<PairingStep, { kind: "success" }>;

export interface Handover {
  /** L'écran du code, tant qu'il est à l'écran. */
  code: CodeStep | null;
  /** Le compte qui vient d'entrer : la feuille se retourne sur lui. */
  guest: SuccessStep | null;
  /** « Bonsoir … » est à l'écran — venu de la feuille (`flown`), ou d'emblée. */
  success: SuccessStep | null;
  flown: boolean;
}

const isCode = (step: PairingStep): step is CodeStep => step.kind === "relayCode" || step.kind === "serverCode";

export function useHandover(step: PairingStep): Handover {
  const still = useReducedMotion() || !MOTION_ENABLED || !FOCUS_SCALES;
  const last = useRef<CodeStep | null>(null);
  const [phase, setPhase] = useState<"idle" | "turn" | "fly" | "done">("idle");
  const paired = step.kind === "success";
  if (isCode(step)) last.current = step;
  else if (!paired) last.current = null;
  const from = last.current;
  // La phase commence dans le rendu même où l'étape change : aucune image sans l'une ni l'autre.
  const now = paired && from && !still && phase === "idle" ? "turn" : phase;

  useEffect(() => {
    if (!paired || !last.current || still) return undefined;
    setPhase("turn");
    const fly = setTimeout(() => setPhase("fly"), TURN_MS);
    const done = setTimeout(() => setPhase("done"), TURN_MS + FLY_MS);
    return () => {
      clearTimeout(fly);
      clearTimeout(done);
      setPhase("idle");
    };
  }, [paired, still]);

  if (!paired) return { code: isCode(step) ? step : null, guest: null, success: null, flown: false };
  const relayed = from !== null && !still;
  return {
    code: relayed && (now === "turn" || now === "fly") ? from : null,
    guest: relayed ? step : null,
    success: !relayed || now === "fly" || now === "done" ? step : null,
    flown: relayed,
  };
}
