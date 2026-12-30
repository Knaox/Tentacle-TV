import { DETAIL_RAIL_KEY, PERSON_RAIL_KEY } from "@tentacle-tv/tv-core";

/** Une route telle que la pile la décrit. */
export interface RouteLike {
  name: string;
  params?: object;
}

/**
 * L'entrée de la navigation qu'une route allume — « Library_<id> » pour une
 * bibliothèque — ou null pour un écran plein cadre (lecteur, bande-annonce,
 * jumelage). Une seule table : le rail actuel, les écrans
 * refondus et ce qui les remplace (erreur, chargement) la lisent.
 */
export function routeRailKey(route: RouteLike | null | undefined): string | null {
  if (!route) return null;
  switch (route.name) {
    case "Home": return "Home";
    case "Recommendations": return "Recommendations";
    // Un genre ou un studio est un morceau de la recherche : « Rechercher » y
    // reste allumé. Une personne n'allume rien.
    case "Search": return "Search";
    case "SearchBrowse": return (route.params as { kind?: string } | undefined)?.kind === "person" ? PERSON_RAIL_KEY : "Search";
    case "Watchlist": return "Watchlist";
    case "Favorites": return "Favorites";
    case "Requests": return "Requests";
    case "Settings": return "Settings";
    // Une fiche porte la barre sans rien y allumer (tv-core `DETAIL_RAIL_KEY`).
    case "MediaDetail": return DETAIL_RAIL_KEY;
    case "Library":
      return `Library_${(route.params as { libraryId?: string } | undefined)?.libraryId ?? ""}`;
    default: return null;
  }
}
