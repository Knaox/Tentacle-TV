/**
 * LA LIGNE DE L'ACCUEIL, une seule à la fois, par ordre d'importance. Pur.
 *  1. le groupe a lancé l'affinité et je n'y suis pas ;
 *  2. on regarde un titre dans mon groupe ;
 *  3. je suis dans un groupe ;
 *  4. des invitations attendent ;
 *  5. le compte est dans un groupe sur un AUTRE appareil (masquable).
 */
import type { WtAffinityView } from "@tentacle-tv/core/generated/WtAffinityView";
import type { WtSessionView } from "@tentacle-tv/core/generated/WtSessionView";

export type HomeStripKind = "affinity" | "playing" | "group" | "invites" | "elsewhere";

type Session = Pick<WtSessionView, "isInGroup" | "live" | "elsewhere"> & { invites: readonly unknown[] };

export function homeStripKind(session: Session | null, pill: WtAffinityView["pill"], elsewhereDismissed: boolean): HomeStripKind | null {
  if (!session) return null;
  if (session.isInGroup) return pill ? "affinity" : session.live ? "playing" : "group";
  if (session.invites.length > 0) return "invites";
  return session.elsewhere && !elsewhereDismissed ? "elsewhere" : null;
}
