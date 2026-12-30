import { useCallback, useMemo, useRef, useState } from "react";
import { railEntryTarget, railExpanded, type TitleFollow } from "@tentacle-tv/tv-core";
import type { NavRailProps } from "../../redesign/nav/NavRail";
import { sameRailGeometry, type NavRailGeometry } from "../../redesign/nav/navGeometry";
import { useFocusStore, type FocusStore } from "../../platform/tvos/focus/focusStore";
import { useContentAfterOutage } from "./useContentAfterOutage";
import { useLibraryPrefetch } from "../library/useLibraryPrefetch";
import { useNavEntries } from "../nav/useNavEntries";
import { useRailArrange, type RailArrange } from "../nav/useRailArrange";
import { openNavigationSettings, useRailActions, useRailFocused } from "../nav/useRailState";
import { useRequestsAccessory } from "../vigie/RequestsEntry";
import { useEntryFocus } from "../../platform/tvos/focus/useEntryFocus";
import { useRowRewind, type RowRewindHandle } from "../../platform/tvos/focus/useRowRewind";

/**
 * Ce qu'un écran refondu AVEC navigation demande au socle — l'accueil, « Pour
 * vous », les bibliothèques, Ma liste, les favoris, la recherche, les
 * réglages. Il reçoit les props de sa `NavRail` et le magasin de focus de sa
 * vue, et confie le reste à `<RedesignScreen screen={…}>` :
 *
 *   const screen = useRedesignScreen({ railKey: "Home", entryKey: "hero:primary" });
 *   return (
 *     <RedesignScreen screen={screen}>
 *       <HomeView nav={screen.nav} … />
 *     </RedesignScreen>
 *   );
 *
 * Un écran SANS navigation (jumelage, fiche, lecteur) n'en a pas besoin :
 * `useFocusStore()` et `<FocusBindingProvider bind={store.binder}>` suffisent.
 */

export interface RedesignScreenOptions {
  /** L'entrée active de la navigation : "Home", "Recommendations",
   *  "Library_<id>", "Watchlist", "Favorites", "Search", "Settings". */
  railKey: string;
  /** La clé focalisée à l'arrivée — et au retour, faute de mieux. Réactive :
   *  elle suit l'état de l'écran (chargement, erreur, contenu). `null` : rien
   *  à viser pour l'instant ; le cadre pose alors une ancre. */
  entryKey?: string | null;
  /** Choisir l'entrée de la page où l'on est ; défaut : rendre le focus au contenu. */
  onReselect?: () => void;
  /** Le magasin de focus de l'écran, quand l'écran en a besoin AVANT ce hook
   *  (sinon il en crée un). */
  focus?: FocusStore;
  /** Ses rangées reviennent au début (l'accueil, « Pour vous » : tv-core
   *  `focus/rowRewind.ts`) — sorties de l'écran, au changement de page par le
   *  rail, et Retour vers la première carte. */
  rewindRows?: boolean;
  /** Au RETOUR sur l'écran (la pile redescend), la clé à viser à la place de
   *  la dernière de contenu — les réglages, au retour du pavé de son code PIN. */
  onReturn?: (contentKey: string | null) => string | null;
  /** Ses listes changent d'ordre pendant qu'on regarde : le focus y suit un titre, jamais une place (`useTitleFollow`). */
  follow?: TitleFollow;
}

export interface RedesignScreenModel {
  nav: NavRailProps;
  focus: FocusStore;
  railKey: string;
  /** Le focus est dans la navigation (elle est ouverte). */
  railFocused: boolean;
  /** Rend le focus au contenu : le dernier élément focalisé, sinon l'entrée. */
  focusContent: () => void;
  /** Ouvre la navigation, le focus sur l'entrée active. */
  focusRail: () => void;
  /** La clé de contenu que viserait `focusContent`. */
  contentKey: () => string | null;
  /** La page n'a rien à viser (elle se charge, elle est vide) : le cadre tient le focus (`PageHold`). */
  anchored: boolean;
  /** L'organisation de la navigation : le menu d'appui maintenu. */
  arrange: RailArrange;
  /** Où sont les capsules de la navigation et quelle largeur elle prend
   *  ouverte (publié par la vue) : les ponts et les raccourcis s'y posent.
   *  `null` tant que la vue ne l'a pas publiée. */
  railGeometry: NavRailGeometry | null;
  /** Les rangées qui reviennent au début, ou null : l'écran n'en a pas. */
  rows: RowRewindHandle | null;
}

export function useRedesignScreen({
  railKey,
  entryKey = null,
  onReselect,
  focus: given,
  rewindRows = false,
  onReturn,
  follow,
}: RedesignScreenOptions): RedesignScreenModel {
  const own = useFocusStore();
  const focus = given ?? own;
  const arrange = useRailArrange(focus, openNavigationSettings);
  const entries = useNavEntries();
  const railFocused = useRailFocused(focus);
  // Les rangées lisent la clé de contenu, qui vient après elles.
  const remembered = useRef<() => string | null>(() => null);
  const rows = useRowRewind(focus, { enabled: rewindRows, remembered: () => remembered.current() });
  // Une rangée revenue au début d'abord, puis ce que l'écran veut viser lui-même.
  const rowsResume = rows?.resume;
  const aim = useCallback((key: string | null) => {
    const kept = rowsResume ? rowsResume(key) : key;
    return onReturn ? onReturn(kept) : kept;
  }, [rowsResume, onReturn]);
  const { contentKey, railHeld, anchored, resume } = useEntryFocus(focus, entryKey, aim, follow);
  remembered.current = contentKey;
  // Une bibliothèque focalisée dans la navigation : sa grille se prépare.
  useLibraryPrefetch(focus);

  const focusContent = useCallback(() => {
    const key = contentKey();
    if (key) focus.claim(key, follow?.aim(key));
  }, [focus, contentKey, follow]);
  useContentAfterOutage(focus, resume);

  const focusRail = useCallback(() => {
    focus.claim(railEntryTarget(railKey, (key) => focus.node(key) !== null));
  }, [focus, railKey]);

  // Quitter l'accueil par le rail (la règle : tv-core `railSelect`) : son
  // instance reste montée sous la page choisie, et UIKit lui rendra le focus
  // qu'elle avait en partant — une entrée du rail, qui rouvrait le rail au
  // retour sur l'accueil, sur l'ancienne page. Le focus repasse donc d'abord
  // dans son contenu, DANS le même geste (`focusNow`) : UIKit retient le
  // contenu. Sur une carte, le DÉBUT de sa rangée : on change de page, la
  // rangée revient au début (`useRowRewind`).
  const refocusContent = useCallback(() => {
    const key = contentKey();
    if (key) focus.focusNow(rows ? rows.startOf(key) : key);
  }, [focus, contentKey, rows]);

  const { onSelect, onLongPress } = useRailActions(railKey, focus, focusContent, arrange, { onReselect, refocusContent });

  // La géométrie que la vue publie : elle bouge avec les bibliothèques et
  // l'élément au-dessus du profil.
  const [railGeometry, setRailGeometry] = useState<NavRailGeometry | null>(null);
  const onGeometry = useCallback(
    (next: NavRailGeometry) => setRailGeometry((previous) => (sameRailGeometry(previous, next) ? previous : next)),
    [],
  );

  // Le menu d'une entrée garde la barre ouverte.
  const { heldKey } = arrange;
  // Un focus que la plateforme pose dans la navigation à l'arrivée ne l'ouvre pas (`railHeld`).
  const expanded = railExpanded({ railFocused: railFocused && !railHeld, heldKey });
  // Les demandes en cours (Vigie), dans le bloc du profil — ou rien.
  const accessory = useRequestsAccessory();
  const nav = useMemo<NavRailProps>(
    () => ({ ...entries, accessory, activeKey: railKey, expanded, heldKey, onSelect, onLongPress, onGeometry }),
    [entries, accessory, railKey, expanded, heldKey, onSelect, onLongPress, onGeometry],
  );

  return { nav, focus, railKey, railFocused, focusContent, focusRail, contentKey, anchored, arrange, railGeometry, rows };
}
