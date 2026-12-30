import { useMemo } from "react";
import { useQuery } from "@tanstack/react-query";
import { useJellyfinClient, useLibraries, useNextUp, useResumeItems, useUserId, useWatchlist } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { TIME_BUDGET_ENOUGH, timeBudgetPicks, type TimeBudgetPick } from "@tentacle-tv/tv-core";

/**
 * Les titres de « Combien de temps avez-vous ? » (tv-core `reco/timeBudget.ts`,
 * les sources du moteur) : les reprises, les épisodes suivants, les titres que la
 * page recommande et Ma liste — déjà en cache pour l'Accueil et pour la page.
 * Rien d'autre ne se demande, sauf :
 *
 * - les films non vus les mieux notés, quand il n'y a pas là de quoi choisir ;
 * - les plus longs, quand la main approche du bout (`long`).
 */
const LIBRARIES_MOST = 2;
const FILMS = 30;
const STALE_MS = 10 * 60_000;

function useUnseenFilms(sortBy: "CommunityRating" | "Runtime", enabled: boolean): MediaItem[] | undefined {
  const client = useJellyfinClient();
  const userId = useUserId();
  const { data: libraries } = useLibraries();
  const ids = useMemo(() => (libraries ?? []).filter((library) => library.CollectionType === "movies").slice(0, LIBRARIES_MOST).map((library) => library.Id), [libraries]);
  const { data } = useQuery({
    queryKey: ["tv-time-budget", sortBy, ids.join(",")],
    enabled: enabled && !!userId && ids.length > 0,
    staleTime: STALE_MS,
    queryFn: async () => {
      const pages = await Promise.all(
        ids.map((id) =>
          client.fetch<{ Items: MediaItem[] }>(
            `/Users/${userId}/Items?ParentId=${id}&Recursive=true&IncludeItemTypes=Movie&Filters=IsUnplayed` +
              `&SortBy=${sortBy}&SortOrder=Descending&Limit=${FILMS}&ExcludeLocationTypes=Virtual&IsMissing=false` +
              `&EnableImageTypes=Primary&ImageTypeLimit=1&EnableUserData=true&EnableTotalRecordCount=false`,
          ),
        ),
      );
      return pages.flatMap((page) => page.Items ?? []);
    },
  });
  return data;
}

export function useTimePicks(suggested: readonly MediaItem[], long: boolean): TimeBudgetPick<MediaItem>[] {
  const resume = useResumeItems().data;
  const nextUp = useNextUp().data;
  const watchlist = useWatchlist().data;
  const known = useMemo(() => timeBudgetPicks({ resume, nextUp, reco: suggested, watchlist }), [resume, nextUp, suggested, watchlist]);
  // Pas avant que les listes du compte aient répondu : une bibliothèque ne se lit pas pour rien.
  const settled = resume !== undefined && nextUp !== undefined && watchlist !== undefined;
  const library = useUnseenFilms("CommunityRating", settled && known.length < TIME_BUDGET_ENOUGH);
  const rivers = useUnseenFilms("Runtime", long);
  return useMemo(
    () => (library || rivers ? timeBudgetPicks({ resume, nextUp, reco: suggested, watchlist, library: known.length < TIME_BUDGET_ENOUGH ? library : undefined, long: rivers }) : known),
    [resume, nextUp, suggested, watchlist, library, rivers, known],
  );
}
