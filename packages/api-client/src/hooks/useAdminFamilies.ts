import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import type {
  AdminCreateFamilyBody,
  AdminFamiliesDto,
  AdminFamilyDto,
  AdminFamilyMemberInput,
  AdminSetFamilyMemberBody,
  AdminSetFamilyOwnerBody,
} from "@tentacle-tv/shared";
import {
  addAdminFamilyMember,
  createAdminFamily,
  dissolveAdminFamily,
  fetchAdminFamilies,
  fetchAdminFamilyCandidates,
  removeAdminFamilyMember,
  setAdminFamilyMember,
  setAdminFamilyOwner,
} from "../family/familyAdminFamiliesApi";
import { useServerCapability } from "./useServerCapabilities";
import { FAMILY_KEY } from "./useFamily";

/**
 * Les familles du serveur dans l'administration (1.50.0, `family.adminFamilies`) : rien n'est
 * demandé tant que le serveur ne déclare pas la capacité. Sous `["family"]` : un geste de la
 * Famille les relit aussi, et chaque geste d'ici relit la Famille (l'administrateur peut en être).
 */
export const ADMIN_FAMILIES_KEY = ["family", "admin-families"] as const;

export function useAdminFamilies(options: { enabled?: boolean } = {}) {
  const declared = useServerCapability("family.adminFamilies");
  return useQuery({
    queryKey: ADMIN_FAMILIES_KEY,
    queryFn: fetchAdminFamilies,
    enabled: declared && (options.enabled ?? true),
    staleTime: 15_000,
  });
}

/** Les comptes que l'administration peut placer, affinés par la saisie. */
export function useAdminFamilyCandidates(query: string, options: { enabled?: boolean } = {}) {
  const declared = useServerCapability("family.adminFamilies");
  return useQuery({
    queryKey: [...ADMIN_FAMILIES_KEY, "candidates", query.trim()],
    queryFn: () => fetchAdminFamilyCandidates(query),
    enabled: declared && (options.enabled ?? true),
    staleTime: 10_000,
  });
}

/** La réponse du serveur remplace la famille dans la liste ; puis tout `["family"]` se relit. */
function useFamilyGesture<V>(run: (vars: V) => Promise<AdminFamilyDto | { dissolved: true }>, dropped?: (vars: V) => string) {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: run,
    onSuccess: (result, vars) => {
      qc.setQueryData<AdminFamiliesDto>(ADMIN_FAMILIES_KEY, (list) => {
        if (!list) return list;
        if ("dissolved" in result) return { ...list, families: list.families.filter((family) => family.id !== dropped?.(vars)) };
        const known = list.families.some((family) => family.id === result.id);
        return {
          ...list,
          families: known ? list.families.map((family) => (family.id === result.id ? result : family)) : [...list.families, result],
        };
      });
    },
    onSettled: () => void qc.invalidateQueries({ queryKey: [...FAMILY_KEY] }),
  });
}

export function useCreateAdminFamily() {
  return useFamilyGesture((body: AdminCreateFamilyBody) => createAdminFamily(body));
}

export function useDissolveAdminFamily() {
  return useFamilyGesture((familyId: string) => dissolveAdminFamily(familyId), (familyId) => familyId);
}

export function useAddAdminFamilyMember() {
  return useFamilyGesture(({ familyId, member }: { familyId: string; member: AdminFamilyMemberInput }) => addAdminFamilyMember(familyId, member));
}

export function useSetAdminFamilyMember() {
  return useFamilyGesture(({ familyId, userId, patch }: { familyId: string; userId: string; patch: AdminSetFamilyMemberBody }) =>
    setAdminFamilyMember(familyId, userId, patch),
  );
}

export function useRemoveAdminFamilyMember() {
  return useFamilyGesture(({ familyId, userId }: { familyId: string; userId: string }) => removeAdminFamilyMember(familyId, userId));
}

export function useSetAdminFamilyOwner() {
  return useFamilyGesture(({ familyId, body }: { familyId: string; body: AdminSetFamilyOwnerBody }) => setAdminFamilyOwner(familyId, body));
}
