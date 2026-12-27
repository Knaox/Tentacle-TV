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

/** Les pages qui sont CHEZ un onglet, d'où qu'on y soit entré : ce que dit leur bouton de retour, ou leur nom. */
const HOME_TABS: Readonly<Record<string, string>> = {
  "library/[libraryId]": "libraries", family: "profile", avatars: "profile", "profile/[section]": "profile", stats: "profile",
  "settings/devices": "profile", "settings/invites": "profile", "settings/media-languages": "profile", "settings/password": "profile",
  "admin/sessions": "profile", support: "profile", about: "profile", credits: "profile", licenses: "profile", "license-text": "profile", "whats-new": "profile",
};

/** L'adresse regardée est-elle chez « Moi » ? La colonne d'une tablette s'allume par adresse, pas par onglet. */
export const isMine = (pathname: string): boolean => pathname === "/profile" || pathname.startsWith("/profile/") || HOME_TABS[pathname.slice(1)] === "profile";

export function shellRootOf(state: { index: number; routes: readonly ShellRoute[] }): ShellRootInfo {
  let at = state.index;
  while (at > 0 && state.routes[at].name !== "octave" && state.routes[at].name !== "(tabs)") at -= 1;
  const root = state.routes[at];
  // La première page posée sur Octave dit de quel côté l'on est passé.
  const over = root.name === "octave" ? FILM_PAGES[state.routes[at + 1]?.name ?? ""] : undefined;
  if (over && state.index > at) return { mode: "films", tab: over, stacked: true };
  const tabs = root.name === "(tabs)" ? root.state : undefined;
  // Ce qu'on ouvre depuis l'une d'elles y reste ; la plus proche sous les yeux compte. Un lien à froid la pose seule, sans racine.
  const home = state.routes.slice(at, state.index + 1).reverse().find((route) => HOME_TABS[route.name]);
  return {
    mode: root.name === "octave" ? "music" : "films",
    tab: home ? HOME_TABS[home.name] : tabs?.routes[tabs.index ?? 0]?.name ?? "index",
    stacked: state.index > at,
  };
}
