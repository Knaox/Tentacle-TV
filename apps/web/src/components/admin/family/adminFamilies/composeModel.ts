import type { AdminCreateFamilyBody, AdminFamilyMemberRole, FamilyErrorBody } from "@tentacle-tv/shared";

/**
 * La composition d'une famille par l'administration, côté écran : les comptes cochés, le
 * propriétaire, le rôle et le droit de chacun — et ce qui empêche encore d'envoyer. Le SERVEUR
 * décide (une famille par compte, limite, interrupteurs) : ce modèle ne fait qu'éviter un envoi
 * voué au refus et dire le refus reçu. Pur : `composeModel.test.ts`.
 */

export interface DraftMember {
  role: AdminFamilyMemberRole;
  createGuests: boolean;
}

export interface ComposeDraft {
  /** Les comptes cochés, dans l'ordre où ils l'ont été. */
  picked: ReadonlyArray<{ userId: string } & DraftMember>;
  ownerId: string | null;
}

export const EMPTY_DRAFT: ComposeDraft = { picked: [], ownerId: null };

/** Cocher ou décocher un compte. Le premier coché devient propriétaire ; le propriétaire décoché
 *  passe la main au premier qui reste. */
export function togglePicked(draft: ComposeDraft, userId: string): ComposeDraft {
  const already = draft.picked.some((entry) => entry.userId === userId);
  const picked = already
    ? draft.picked.filter((entry) => entry.userId !== userId)
    : [...draft.picked, { userId, role: "member" as const, createGuests: false }];
  const ownerId = draft.ownerId && picked.some((entry) => entry.userId === draft.ownerId) ? draft.ownerId : (picked[0]?.userId ?? null);
  return { picked, ownerId };
}

export function setOwner(draft: ComposeDraft, userId: string): ComposeDraft {
  return draft.picked.some((entry) => entry.userId === userId) ? { ...draft, ownerId: userId } : draft;
}

export function setMemberDraft(draft: ComposeDraft, userId: string, patch: Partial<DraftMember>): ComposeDraft {
  return { ...draft, picked: draft.picked.map((entry) => (entry.userId === userId ? { ...entry, ...patch } : entry)) };
}

export type DraftIssue = "empty" | "pickOwner" | "tooMany";

/** Ce qui empêche d'envoyer ; null : prêt. */
export function draftIssue(draft: ComposeDraft, maxProfiles: number): DraftIssue | null {
  if (draft.picked.length === 0) return "empty";
  if (!draft.ownerId) return "pickOwner";
  if (draft.picked.length > maxProfiles) return "tooMany";
  return null;
}

/** Le corps envoyé : le propriétaire à part, les autres avec leur rôle et leur droit. */
export function composeBody(draft: ComposeDraft): AdminCreateFamilyBody | null {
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
export function refusalText(error: (FamilyErrorBody & { userId?: string }) | null): { key: string; userId: string | null } {
  const code = error?.code.replace(/^family\./, "") ?? "";
  return { key: KNOWN_ERRORS.has(code) ? `error_${code}` : "error_generic", userId: error?.userId ?? null };
}
