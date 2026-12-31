import { useQuery } from "@tanstack/react-query";
import { useTentacleConfig, useUserId } from "@tentacle-tv/api-client";
import type { DirectAccountsState } from "@tentacle-tv/core/generated/DirectAccountsState";
import { directDeviceMode } from "@tentacle-tv/tv-core";
import { askEngine } from "../../core/askEngine";

/** Les comptes de la TV changent par un geste fait ici : relus à la minute, et après chacun (`DIRECT_ACCOUNTS_KEY`). */
const STALE_MS = 60_000;
export const DIRECT_ACCOUNTS_KEY = ["direct-accounts"] as const;

async function readAccounts(): Promise<DirectAccountsState> {
  const answer = await askEngine({ domain: "accounts", type: "directState" });
  if (!answer.ok) throw new Error(answer.code);
  return answer.data;
}

/** Le compte Jellyfin ouvert SANS serveur Tentacle, tel que le moteur le connaît ; `active` : la TV est dans ce cas. */
export function useDirectAccount() {
  const { storage } = useTentacleConfig();
  const userId = useUserId();
  const active = directDeviceMode(storage) === "session";
  const { data } = useQuery({ queryKey: [...DIRECT_ACCOUNTS_KEY, userId], queryFn: readAccounts, enabled: active, staleTime: STALE_MS });
  return {
    active,
    account: (active && data?.picker.profiles.find((profile) => profile.current)) || null,
    /** Cette TV sait garder un code PIN. */
    pinAvailable: data?.localPinAvailable === true,
  };
}
