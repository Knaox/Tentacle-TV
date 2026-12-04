import {
  familyErrorOf,
  familyPath,
  type AdminCreateFamilyBody,
  type AdminFamiliesDto,
  type AdminFamilyCandidateDto,
  type AdminFamilyDto,
  type AdminFamilyMemberInput,
  type AdminSetFamilyMemberBody,
  type AdminSetFamilyOwnerBody,
  type FamilyErrorBody,
} from "@tentacle-tv/shared";
import { TentacleApiError, tentacleApiFetch } from "../hooks/usePreferences";

/**
 * Les familles composées par l'ADMINISTRATION (serveur 1.50.0, capacité `family.adminFamilies`) :
 * un administrateur, en session personnelle. Chaque geste rend la famille telle que le serveur
 * la garde (`AdminFamilyDto`) — l'écran affiche la réponse, jamais ce qu'il a cliqué.
 */

function send<T>(path: string, method: "POST" | "PUT" | "DELETE", body?: unknown): Promise<T> {
  return tentacleApiFetch<T>(path, { method, ...(body !== undefined && { body: JSON.stringify(body) }) });
}

/** Le refus de l'administration, et le compte qu'il nomme (`userId`) s'il en nomme un. */
export function adminFamilyErrorFromApi(error: unknown): (FamilyErrorBody & { userId?: string }) | null {
  if (!(error instanceof TentacleApiError)) return null;
  const body = familyErrorOf(error.message);
  if (!body) return null;
  try {
    const userId = (JSON.parse(error.message) as { userId?: unknown }).userId;
    return typeof userId === "string" ? { ...body, userId } : body;
  } catch {
    return body;
  }
}

export function fetchAdminFamilies(): Promise<AdminFamiliesDto> {
  return tentacleApiFetch<AdminFamiliesDto>(familyPath("adminFamilies"));
}

export function fetchAdminFamilyCandidates(query: string): Promise<AdminFamilyCandidateDto[]> {
  const q = query.trim();
  return tentacleApiFetch<AdminFamilyCandidateDto[]>(`${familyPath("adminFamilyCandidates")}${q ? `?q=${encodeURIComponent(q)}` : ""}`);
}

export function createAdminFamily(body: AdminCreateFamilyBody): Promise<AdminFamilyDto> {
  return send<AdminFamilyDto>(familyPath("adminCreateFamily"), "POST", body);
}

export function dissolveAdminFamily(familyId: string): Promise<{ dissolved: true }> {
  return send(familyPath("adminDissolveFamily", { familyId }), "DELETE");
}

export function addAdminFamilyMember(familyId: string, member: AdminFamilyMemberInput): Promise<AdminFamilyDto> {
  return send<AdminFamilyDto>(familyPath("adminAddFamilyMember", { familyId }), "POST", member);
}

export function setAdminFamilyMember(familyId: string, userId: string, patch: AdminSetFamilyMemberBody): Promise<AdminFamilyDto> {
  return send<AdminFamilyDto>(familyPath("adminSetFamilyMember", { familyId, userId }), "PUT", patch);
}

export function removeAdminFamilyMember(familyId: string, userId: string): Promise<AdminFamilyDto> {
  return send<AdminFamilyDto>(familyPath("adminRemoveFamilyMember", { familyId, userId }), "DELETE");
}

/** Un membre devient le propriétaire ; l'ancien reste membre (ou parent). */
export function setAdminFamilyOwner(familyId: string, body: AdminSetFamilyOwnerBody): Promise<AdminFamilyDto> {
  return send<AdminFamilyDto>(familyPath("adminSetFamilyOwner", { familyId }), "PUT", body);
}
