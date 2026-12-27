import { useCoreQuery } from "@tentacle-tv/api-client";
import { useAppSession } from "@/session/useAppSession";

/** La famille telle que la page la montre : la même lecture pour la page, son entrée dans les réglages et sa pastille. */
export function useFamilyPage() {
  const { mode } = useAppSession();
  return useCoreQuery(mode === null ? null : { domain: "family", type: "familyPage" } as const);
}
