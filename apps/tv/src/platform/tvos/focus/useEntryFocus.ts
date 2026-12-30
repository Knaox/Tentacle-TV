import { useCallback, useEffect, useReducer, useRef, useState } from "react";
import { useFocusEffect, useNavigation } from "@react-navigation/native";
import {
  STATUS_ANCHOR_KEY,
  anchorHandsOver,
  closeArrival,
  closesArrival,
  contentKeyOf,
  entryClaim,
  entryOrAnchor,
  focusHolderAfter,
  focusHolderGone,
  holdsArrival,
  keepsAnchor,
  lastContentAfter,
  preferEntry,
  railHeldByArrival,
  railTakenByLoss,
  returnClaim,
  startArrival,
  type FocusHolder,
  type ScreenArrival,
  type TitleFollow,
} from "@tentacle-tv/tv-core";
import type { FocusExtras, FocusStore } from "./focusStore";
import { isNavKey } from "../../../redesignWiring/nav/useRailState";

/**
 * Où va le focus quand on arrive sur un écran refondu, et quand on y revient
 * — la règle de tv-core (`focus/screenEntry.ts`), appliquée :
 *
 * - à l'ARRIVÉE, l'entrée (`entryKey`) porte `hasTVPreferredFocus` dès son
 *   premier rendu : sa cible demande le focus en se montant, avant que tvOS
 *   n'en donne un de lui-même — sinon la navigation, en haut à gauche, le
 *   prenait et s'ouvrait le temps d'un éclair. Une réclamation suit, pour la
 *   cible déjà montée quand l'entrée change (chargement → contenu) ;
 * - le premier focus posé dans le contenu CLÔT l'arrivée : l'entrée lâche sa
 *   préférence. L'utilisateur qui gagne la navigation pendant un chargement
 *   la clôt aussi — une affiche arrivée plus tard ne lui volera pas le focus ;
 * - un focus que la PLATEFORME pose dans la navigation pendant l'arrivée
 *   (tvOS, au bout d'une transition : ce qui est en haut à gauche) ne l'ouvre
 *   pas (`railHeld`), et l'entrée se réclame aussitôt (tv-core
 *   `railHeldByArrival`) ;
 * - au RETOUR (la pile redescend sur l'écran), le focus revient au dernier
 *   élément de contenu qui l'avait, s'il est encore là ; sinon à l'entrée.
 *   `onReturn` peut lui en substituer une autre — le début de sa rangée, quand
 *   on revient sur l'accueil par le rail (`useRowRewind`) ;
 * - `follow` (une page dont les listes changent d'ordre) : cet élément est un
 *   TITRE, sa clé se relit à chaque usage (tv-core `focus/titleFollow`) ;
 * - une page SANS entrée (`null` : elle se charge) vise son ancre (`anchored`,
 *   tv-core `entryOrAnchor`), que le cadre de l'écran monte (`PageHold`) : il y a
 *   toujours une cible, sinon Retour fermerait l'app. Elle passe la main au
 *   contenu, et ne s'en va qu'une fois le focus pris : rien ne transite par la
 *   navigation.
 */

const PREFERRED: FocusExtras = { native: { hasTVPreferredFocus: true } };

export interface EntryFocus {
  /** La clé de contenu à viser : la dernière focalisée si elle est montée, sinon l'entrée. */
  contentKey: () => string | null;
  /** La navigation a un focus que la plateforme y a posé pendant l'arrivée : elle ne s'ouvre pas. */
  railHeld: boolean;
  /** L'ancre est à monter : la page n'a rien d'autre à viser, ou le contenu n'a pas encore pris le focus. */
  anchored: boolean;
  /** Une surface posée par-dessus l'écran s'en va avec le focus (le voile hors ligne) : l'écran reprend son contenu. */
  resume: () => void;
}

interface Arrival {
  state: ScreenArrival;
  /** La réclamation en cours de l'entrée. */
  cancel: (() => void) | null;
}

export function useEntryFocus(
  focus: FocusStore,
  wanted: string | null,
  onReturn?: (contentKey: string | null) => string | null,
  follow?: TitleFollow,
): EntryFocus {
  const entryKey = entryOrAnchor(wanted);
  const mounted = useRef(false);
  const anchored = keepsAnchor({ entryKey, mounted: mounted.current, focusedKey: focus.focusedKey() });
  mounted.current = anchored;
  const [, refresh] = useReducer((n: number) => n + 1, 0);
  const entryRef = useRef(entryKey);
  entryRef.current = entryKey;
  const onReturnRef = useRef(onReturn);
  onReturnRef.current = onReturn;
  const lastContent = useRef<string | null>(null);
  const [railHeld, setRailHeld] = useState(false);
  const arrivalRef = useRef<Arrival | null>(null);
  arrivalRef.current ??= { state: startArrival(Date.now()), cancel: null };
  const arrival = arrivalRef.current;

  // Pendant l'arrivée, l'entrée courante porte la préférence — posée AVANT le
  // rendu des cibles (l'écran rend sa vue après ce hook).
  const preference = preferEntry(arrival.state, entryKey);
  if (preference.change) {
    arrival.state = preference.arrival;
    if (preference.change.unprefer) focus.bind(preference.change.unprefer, null);
    if (preference.change.prefer) focus.bind(preference.change.prefer, PREFERRED);
  }

  const endArrival = useCallback(() => {
    const current = arrivalRef.current!;
    const closed = closeArrival(current.state);
    if (closed.arrival === current.state) return;
    current.state = closed.arrival;
    current.cancel?.();
    current.cancel = null;
    if (closed.unprefer) focus.bind(closed.unprefer, null);
  }, [focus]);

  // L'entrée qui change pendant l'arrivée : la réclamer (visée dès son montage).
  useEffect(() => {
    const current = arrivalRef.current!;
    const key = entryClaim(current.state, entryKey) ?? anchorHandsOver(entryKey, focus.focusedKey());
    if (!key) return;
    current.cancel?.();
    current.cancel = focus.claim(key);
  }, [focus, entryKey]);

  const contentKey = useCallback(
    () => contentKeyOf(follow ? follow.keyNow(lastContent.current) : lastContent.current, entryRef.current, (key) => focus.node(key) !== null),
    [focus, follow],
  );

  // Qui a tenu le focus en dernier : disparu, la plateforme le pose seule dans la navigation, et l'arrivée se rouvre (tv-core `railTakenByLoss`).
  const holder = useRef<FocusHolder | null>(null);
  const navigation = useNavigation();
  useEffect(
    () =>
      focus.subscribe((key, focused, passing) => {
        // Le focus quitte l'ancre : le cadre la retire, si la page a de quoi viser.
        if (key === STATUS_ANCHOR_KEY && !focused) refresh();
        const now = Date.now();
        const lost = focused && !passing && railTakenByLoss(holder.current, (candidate) => focus.node(candidate) !== null, now);
        if (!passing) holder.current = focusHolderAfter(holder.current, key, focused, now);
        // Un focus de PASSAGE (Android) n'est ni l'utilisateur ni du contenu : rien.
        if (!focused || passing) return;
        const inRail = isNavKey(key);
        if (!inRail) setRailHeld(false);
        // L'ancre d'un chargement tient le focus, elle n'est pas du contenu (tv-core `holdsArrival`).
        if (holdsArrival(key)) return;
        // Un écran COUVERT (une fiche poussée par-dessus) : Android y pose
        // parfois un focus de passage — le premier focalisable visible, le
        // temps que l'écran poussé prenne le sien —, tvOS jamais. Il ne compte
        // pas : le retour rend la carte d'où l'on est parti.
        if (!navigation.isFocused()) return;
        const current = arrivalRef.current!;
        if (inRail && lost) current.state = startArrival(now);
        // La plateforme l'a posé dans la navigation pendant l'arrivée : elle
        // reste fermée, et l'entrée se réclame tout de suite (tv-core).
        if (inRail && railHeldByArrival(current.state, now)) {
          setRailHeld(true);
          const entry = entryClaim(current.state, entryRef.current);
          if (entry) {
            current.cancel?.();
            current.cancel = focus.claim(entry);
          }
          return;
        }
        setRailHeld(false);
        lastContent.current = lastContentAfter(lastContent.current, key, inRail);
        if (closesArrival(current.state, inRail, now)) endArrival();
      }),
    [focus, endArrival, navigation],
  );
  useEffect(() => () => arrivalRef.current?.cancel?.(), []);

  // Le retour : l'écran regagne le focus de la pile (lecteur, fiche refermés).
  const first = useRef(true);
  useFocusEffect(
    useCallback(() => {
      const firstPassage = first.current;
      first.current = false;
      const remembered = contentKey();
      const key = returnClaim(firstPassage, firstPassage || !onReturnRef.current ? remembered : onReturnRef.current(remembered));
      return key ? focus.claim(key, follow?.aim(key)) : undefined;
    }, [focus, contentKey, follow]),
  );

  const resume = useCallback(() => {
    holder.current = focusHolderGone(Date.now());
    const key = contentKey();
    if (key) focus.claim(key, follow?.aim(key));
  }, [focus, contentKey, follow]);

  return { contentKey, railHeld, anchored, resume };
}
