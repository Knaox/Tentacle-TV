import type { AdminCreateFamilyBody, AdminFamilyMemberRole } from "./familyAdmin";
import type { FamilyErrorBody } from "./familyProtocol";

/**
 * La composition d'une famille par l'administration, côté écran (web aujourd'hui ; le bureau, le jour
 * venu, la porte dans le moteur sans la réécrire) : les comptes cochés, le
 * propriétaire, le rôle et le droit de chacun — et ce qui empêche encore d'envoyer. Le SERVEUR
 * décide (une famille par compte, limite, interrupteurs) : ce modèle ne fait qu'éviter un envoi
 * voué au refus et dire le refus reçu. Pur : `familyAdminCompose.test.ts`. Pas un miroir : le serveur n'en a pas besoin.
 */

export interface AdminComposeMember {
  role: AdminFamilyMemberRole;
  createGuests: boolean;
}

export interface AdminComposeDraft {
  /** Les comptes cochés, dans l'ordre où ils l'ont été. */
  picked: ReadonlyArray<{ userId: string } & AdminComposeMember>;
  ownerId: string | null;
}

export const ADMIN_COMPOSE_EMPTY: AdminComposeDraft = { picked: [], ownerId: null };

/** Cocher ou décocher un compte. Le premier coché devient propriétaire ; le propriétaire décoché
 *  passe la main au premier qui reste. */
export function adminComposeToggle(draft: AdminComposeDraft, userId: string): AdminComposeDraft {
  const already = draft.picked.some((entry) => entry.userId === userId);
  const picked = already
    ? draft.picked.filter((entry) => entry.userId !== userId)
    : [...draft.picked, { userId, role: "member" as const, createGuests: false }];
  const ownerId = draft.ownerId && picked.some((entry) => entry.userId === draft.ownerId) ? draft.ownerId : (picked[0]?.userId ?? null);
  return { picked, ownerId };
}

export function adminComposeSetOwner(draft: AdminComposeDraft, userId: string): AdminComposeDraft {
  return draft.picked.some((entry) => entry.userId === userId) ? { ...draft, ownerId: userId } : draft;
}

export function adminComposeSetMember(draft: AdminComposeDraft, userId: string, patch: Partial<AdminComposeMember>): AdminComposeDraft {
  return { ...draft, picked: draft.picked.map((entry) => (entry.userId === userId ? { ...entry, ...patch } : entry)) };
}

export type AdminComposeIssue = "empty" | "pickOwner" | "tooMany";

/** Ce qui empêche d'envoyer ; null : prêt. */
export function adminComposeIssue(draft: AdminComposeDraft, maxProfiles: number): AdminComposeIssue | null {
  if (draft.picked.length === 0) return "empty";
  if (!draft.ownerId) return "pickOwner";
  if (draft.picked.length > maxProfiles) return "tooMany";
  return null;
}

/** Le corps envoyé : le propriétaire à part, les autres avec leur rôle et leur droit. */
export function adminComposeBody(draft: AdminComposeDraft): AdminCreateFamilyBody | null {
  if (!draft.ownerId) return null;
  return {
    ownerUserId: draft.ownerId,
    members: draft.picked
      .filter((entry) => entry.userId !== draft.ownerId)
      .map(({ userId, role, createGuests }) => ({ userId, role, createGuests })),
  };
}

const KNOWN_ERRORS = new Set([
  "already_in_family", "already_member", "candidate_invalid", "full", "disabled", "guests_disabled",
  "member_parental_refused", "not_found", "owner_must_dissolve", "jellyfin_unavailable",
]);

/** La clé du texte d'un refus (espace `familyAdmin`) et le compte qu'il nomme. */
export function adminFamilyRefusalText(error: (FamilyErrorBody & { userId?: string }) | null): { key: string; userId: string | null } {
  const code = error?.code.replace(/^family\./, "") ?? "";
  return { key: KNOWN_ERRORS.has(code) ? `error_${code}` : "error_generic", userId: error?.userId ?? null };
}
