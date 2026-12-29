/**
 * Octave (mobile) — la règle PURE des droits du registre : une entrée s'affiche, se tait ou attend. `false` la masque ; `null`
 * (pas encore connu) attend, sans rien montrer qui clignoterait.
 */

import type { OctaveGated, OctaveRequirement } from "./octaveRegistryTypes";

export type OctaveRequirementState = "met" | "unmet" | "pending";

export function octaveRequirementState(allowed: boolean | null): OctaveRequirementState {
  if (allowed === null) return "pending";
  return allowed ? "met" : "unmet";
}

/** Le composant et son droit, quelle que soit la forme de l'entrée. */
export function gatedEntry<T extends object>(entry: OctaveGated<T> | undefined): { component: T; requires?: OctaveRequirement } | null {
  if (!entry) return null;
  // Un composant `memo` ou `forwardRef` est un objet aussi, mais sans champ `component`.
  if (typeof entry === "object" && "component" in entry) return entry as { component: T; requires?: OctaveRequirement };
  return { component: entry as T };
}
