import { useQueryClient } from "@tanstack/react-query";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import type { ProfileRefusal } from "@tentacle-tv/tv-core";
import { askEngine } from "../../core/askEngine";
import type { OwnPinPort } from "./ownPinPort";
import { DIRECT_ACCOUNTS_KEY, useDirectAccount } from "./useDirectAccount";

const FAILED: ProfileRefusal = { kind: "failed", code: null };

/**
 * SON code PIN SANS serveur Tentacle : le moteur vérifie l'actuel (mêmes essais, même blocage qu'à l'ouverture), garde le
 * nouveau et le range chez Jellyfin — il suit le compte sur ses autres appareils (`accounts/directSetPin`).
 */
export function useDirectOwnPin(): OwnPinPort {
  const { account } = useDirectAccount();
  const queryClient = useQueryClient();
  return {
    who: account && { id: account.key, name: account.name, color: account.color as FamilyProfileColor, hasPin: account.hasPin, avatarUri: account.photoUrl ?? undefined },
    save: async ({ pin, currentPin }) => {
      if (!account) return FAILED;
      const answer = await askEngine({ domain: "accounts", type: "directSetPin", account: account.account, next: pin, current: currentPin ?? null });
      void queryClient.invalidateQueries({ queryKey: [...DIRECT_ACCOUNTS_KEY] });
      return answer.ok ? (answer.data.refusal as ProfileRefusal | null) : FAILED;
    },
  };
}
