/**
 * Dans quelle coquille se trouve l'écran regardé : celle des films ou celle d'Octave. La plus proche sous lui
 * compte, pas la première de la pile : un lien reçu (`tentacle://octave/…`, un partage) pose Octave PAR-DESSUS les
 * films, et sa barre doit être la sienne. L'inverse aussi : une page de films ouverte par un lien au-dessus d'Octave porte
 * la barre des films.
 */
interface ShellRoute {
  name: string;
  state?: { index?: number; routes: readonly { name: string }[] };
}

export interface ShellRootInfo {
  mode: "films" | "music";
  /** L'onglet de la coquille des films, même quand une page le recouvre. */
  tab: string;
  /** Une page recouvre la racine de cette coquille. */
  stacked: boolean;
}

/** Les pages qui ne parlent que de films et de séries, et l'onglet qu'elles allument quand rien d'autre ne le dit. */
const FILM_PAGES: Readonly<Record<string, string>> = {
  "library/[libraryId]": "libraries", "media/[itemId]": "index", "person/[personId]": "index", search: "index", watchlist: "index", favorites: "index",
};

export function shellRootOf(state: { index: number; routes: readonly ShellRoute[] }): ShellRootInfo {
  let at = state.index;
  while (at > 0 && state.routes[at].name !== "octave" && state.routes[at].name !== "(tabs)") at -= 1;
  const root = state.routes[at];
  // La première page posée sur Octave dit de quel côté l'on est passé.
  const over = root.name === "octave" ? FILM_PAGES[state.routes[at + 1]?.name ?? ""] : undefined;
  if (over && state.index > at) return { mode: "films", tab: over, stacked: true };
  const tabs = root.name === "(tabs)" ? root.state : undefined;
  return {
    mode: root.name === "octave" ? "music" : "films",
    // Une bibliothèque, d'où qu'on l'ouvre, est dans « Bibliothèque ».
    tab: state.routes[at + 1]?.name === "library/[libraryId]" && state.index > at ? "libraries" : tabs?.routes[tabs.index ?? 0]?.name ?? "index",
    stacked: state.index > at,
  };
}
