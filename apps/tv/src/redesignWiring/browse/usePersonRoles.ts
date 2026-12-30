import { useCallback, useMemo, useState } from "react";
import { useQueries } from "@tanstack/react-query";
import { useJellyfinClient, useUserId } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";

/**
 * Les RÔLES d'une personne dans ses titres (« Dans le rôle de Walter Burns ») :
 * la recherche n'en dit que le métier, la distribution de chaque titre les
 * porte. Lue par lots, sans images ni état de lecture, à mesure que le focus
 * avance : une longue filmographie ne se demande jamais d'un coup.
 */
const CHUNK = 20;
/** Un lot se demande quand le focus en est à tant de cartes. */
const AHEAD = 6;
const STALE_MS = 10 * 60_000;

export interface PersonRoles {
  /** Le personnage joué dans ce titre ; absent : inconnu, ou un autre métier. */
  roleIn: (itemId: string) => string | undefined;
  /** Le focus est sur ce titre. */
  onFocus: (itemId: string) => void;
}

export function usePersonRoles(personId: string | undefined, ids: readonly string[]): PersonRoles {
  const client = useJellyfinClient();
  const userId = useUserId();
  const [reach, setReach] = useState(1);
  const chunks = useMemo(() => {
    const out: string[][] = [];
    for (let i = 0; i < ids.length; i += CHUNK) out.push(ids.slice(i, i + CHUNK));
    return out;
  }, [ids]);
  const results = useQueries({
    queries: chunks.slice(0, reach).map((chunk) => ({
      queryKey: ["tv-person-roles", personId, chunk.join(",")] as const,
      queryFn: () =>
        client
          .fetch<{ Items?: MediaItem[] }>(`/Users/${userId}/Items?Ids=${chunk.join(",")}&Fields=People&EnableImages=false&EnableUserData=false&EnableTotalRecordCount=false`)
          .then((response) =>
            Object.fromEntries((response.Items ?? []).map((item) => [item.Id, item.People?.find((person) => person.Id === personId && person.Role)?.Role ?? ""])),
          ),
      enabled: !!personId && !!userId,
      staleTime: STALE_MS,
    })),
  });
  const stamp = results.map((result) => result.dataUpdatedAt).join("|");
  // eslint-disable-next-line react-hooks/exhaustive-deps -- un tableau neuf à chaque rendu : `stamp` dit quand un lot a répondu.
  const roles = useMemo(() => Object.assign({}, ...results.map((result) => result.data ?? {})) as Record<string, string>, [stamp]);
  const roleIn = useCallback((itemId: string) => roles[itemId] || undefined, [roles]);
  const onFocus = useCallback((itemId: string) => {
    const wanted = Math.ceil((ids.indexOf(itemId) + 1 + AHEAD) / CHUNK);
    setReach((current) => Math.max(current, wanted));
  }, [ids]);
  return { roleIn, onFocus };
}
