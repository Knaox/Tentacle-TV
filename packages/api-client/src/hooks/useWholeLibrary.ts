import { useQuery } from "@tanstack/react-query";
import { catalogFilterParams, catalogItemTypes, type CatalogFilters } from "./useLibraryCatalog";
import { fetchLibraryFacts, fetchWholeLibrary, type LibraryFacts, type WholeLibraryTitle } from "./wholeLibrary";
import { useJellyfinClient } from "./useJellyfinClient";
import { useUserId } from "./useUserId";

const STALE_TIME = 10 * 60 * 1000;
/** Ce qu'on a tant qu'un nouveau filtre se lit : la page ne se vide pas (v4 : `keepPreviousData`, v5 : `placeholderData`). */
const KEEP_PREVIOUS = { keepPreviousData: true, placeholderData: (previous: unknown) => previous } as object;

/** La bibliothèque entière que gardent ces filtres, pour un mur rangé par couleur. */
export function useWholeLibrary(libraryId: string | undefined, filters: CatalogFilters, enabled = true) {
  const client = useJellyfinClient();
  const userId = useUserId();
  return useQuery<WholeLibraryTitle[]>({
    queryKey: ["library", "whole", libraryId, filters.sortBy, filters.sortOrder, catalogItemTypes(filters), catalogFilterParams(filters), filters.fields],
    queryFn: () => fetchWholeLibrary(client, userId ?? "", libraryId ?? "", filters),
    enabled: enabled && !!userId && !!libraryId,
    staleTime: STALE_TIME,
    ...KEEP_PREVIOUS,
  });
}

/**
 * La durée et les décennies d'une bibliothèque. `count` : son nombre de titres,
 * qui fait partie de la clé — un film de plus et le relevé se refait, sinon une
 * seule fois par lancement.
 */
export function useLibraryFacts(libraryId: string | undefined, count: number | undefined, enabled = true) {
  const client = useJellyfinClient();
  const userId = useUserId();
  return useQuery<LibraryFacts>({
    queryKey: ["library", "facts", libraryId, count],
    queryFn: () => fetchLibraryFacts(client, userId ?? "", libraryId ?? ""),
    enabled: enabled && !!userId && !!libraryId && !!count,
    staleTime: Infinity,
    retry: 1,
  });
}
