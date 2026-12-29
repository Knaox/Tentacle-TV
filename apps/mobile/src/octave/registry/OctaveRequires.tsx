/**
 * Octave (mobile) — la GARDE d'une entrée du registre : `children` seulement si son droit est là (`octaveRequirementState`),
 * `unmet` une fois l'absence établie, rien tant qu'on ne sait pas. Le droit vient du crochet que l'entrée déclare.
 */

import type { ReactNode } from "react";
import type { OctaveRequirement } from "./octaveRegistryTypes";
import { octaveRequirementState } from "./octaveRequirement";

interface Props {
  requires?: OctaveRequirement;
  children: ReactNode;
  /** Rendu quand le droit manque (une redirection, rien par défaut). */
  unmet?: ReactNode;
}

function Allowed({ requires, children, unmet = null }: Props & { requires: OctaveRequirement }) {
  const state = octaveRequirementState(requires.useAllowed());
  if (state === "pending") return null;
  return <>{state === "met" ? children : unmet}</>;
}

export function OctaveRequires({ requires, children, unmet }: Props) {
  return requires ? <Allowed requires={requires} unmet={unmet}>{children}</Allowed> : <>{children}</>;
}
