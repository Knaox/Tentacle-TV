import type { NavEntry, NavRailProps } from "../../../../src/redesign/nav/NavRail";
import { DEMO_USERS, demoFace } from "./demoData";

/**
 * La barre de l'artefact (`js/kit.js`, `rail`) : mêmes entrées, même ordre,
 * mêmes pictogrammes, la même personne en bas.
 */

const LIBRARIES: NavEntry[] = [
  { key: "Library_films", label: "Films", icon: "film" },
  { key: "Library_courts", label: "Courts métrages", icon: "filmStrip" },
  { key: "Library_series", label: "Séries", icon: "tv" },
];

/** La page courante d'une scène : `rail(…)` de l'artefact en clés de l'app. */
export type DemoNavKey = "Search" | "Home" | "Recommendations" | "Watchlist" | "Favorites" | "Library_films" | "Library_courts" | "Library_series" | "Requests" | "Settings" | "";

export function demoNav(activeKey: DemoNavKey, extra: Partial<NavRailProps> = {}): NavRailProps {
  return {
    search: { key: "Search", label: "Rechercher", icon: "search" },
    entries: [
      { key: "Home", label: "Accueil", icon: "home" },
      { key: "Recommendations", label: "Pour vous", icon: "sparkles" },
      { key: "Watchlist", label: "Ma liste", icon: "bookmark" },
      { key: "Favorites", label: "Mes favoris", icon: "heart" },
      ...LIBRARIES,
    ],
    switcher: { key: "SwitchProfile", label: "Changer de profil", current: null, badge: null },
    account: { key: "Settings", label: DEMO_USERS.nora.name, caption: "Réglages", icon: "settings", portrait: { uri: demoFace("nora"), color: null } },
    activeKey,
    expanded: false,
    ...extra,
  };
}
