import { useCallback, useRef, useState } from "react";
import { filterSheetEntryKey, isManyChoice, type FilterCriterion } from "@tentacle-tv/tv-core";
import type { FocusStore } from "../../platform/tvos/focus/focusStore";
import { useFilterSheetFocus } from "../../platform/tvos/screens/library";
import type { ChoiceSheetModel, FilterMenuModel, FilterSheetStack, LibraryFilterKey } from "../../redesign/screens/library/libraryTypes";
import { useBackLayer } from "../back/BackScope";

export type FilterUpdate<S> = (effect: (state: S) => S) => void;

/** Ce qu'une page sait faire de son état — pur, sans React. */
export interface FilterSheetsModel<S> {
  /** La liste d'un critère, mise en mots ; `null` : ce critère n'en a pas. */
  choiceOf: (key: LibraryFilterKey, state: S) => ChoiceSheetModel | null;
  /** Un choix dans une liste. */
  apply: (state: S, key: LibraryFilterKey, id: string) => S;
  /** Le volet « Filtrer » : ses lignes, une bascule (ou `null` : sa liste s'ouvre), « Tout effacer ». */
  menu?: {
    of: (state: S) => FilterMenuModel;
    toggle: (state: S, criterion: FilterCriterion) => S | null;
    clear: (state: S) => S;
  };
}

export interface FilterSheets {
  /** Les volets ouverts, mis en mots ; rien quand aucun ne l'est. */
  sheet: FilterSheetStack | null;
  openSheet: (key: LibraryFilterKey) => void;
  /** Menu, Retour ou « Voir N titres » : le volet du dessus se referme. */
  closeSheet: () => void;
  /** Les volets ont fini de s'effacer, leur Modal se retire : le focus revient à sa pastille. */
  onSheetExited: () => void;
  /** Un volet couvre l'écran : de son ouverture à la fin de son fondu de sortie. */
  covering: boolean;
  onSheetOption: (filter: LibraryFilterKey, id: string) => void;
  onSheetRow: (criterion: FilterCriterion) => void;
  onSheetClear: () => void;
  onSheetApply: () => void;
}

/** Ce qui est ouvert : le volet « Filtrer » (`menu`), une liste (`choice`), ou elle par-dessus lui. */
interface Open {
  /** La pastille qui l'a ouvert. */
  pill: LibraryFilterKey;
  menu: boolean;
  choice: LibraryFilterKey | null;
  entry: string;
}

/**
 * Les volets d'une bibliothèque ou d'une liste (artefact « Mue TV ») : lequel est
 * ouvert, ce qu'il montre, et le focus qui va avec. Un choix unique s'applique et
 * se referme ; les genres et les plateformes se cumulent, leur liste reste
 * ouverte. La liste d'un critère refermée, on retrouve le volet « Filtrer » sur sa
 * ligne ; lui refermé, la pastille qui l'avait ouvert.
 *
 * L'entrée d'un volet est figée à son ouverture : cocher en série ne fait pas
 * sauter le focus. Il vit dans une Modal, où aucune préférence de focus n'est
 * honorée : seule l'entrée y est focalisable à l'ouverture (`useChoiceEntry`).
 *
 * `model` se lit au moment du geste : il peut changer à chaque rendu (ses
 * libellés, le compte de « Voir N titres ») sans changer les gestionnaires.
 */
export function useFilterSheets<S>(state: S, update: FilterUpdate<S>, focus: FocusStore, model: FilterSheetsModel<S>): FilterSheets {
  const [open, setOpen] = useState<Open | null>(null);
  // Couvert jusqu'à la fin du fondu de sortie : ce qu'un volet cachait se met à jour une fois le fondu joué.
  const [covering, setCovering] = useState(false);
  const latest = useRef({ state, model });
  latest.current = { state, model };

  const menu = open?.menu ? model.menu?.of(state) ?? null : null;
  const choice = open?.choice ? model.choiceOf(open.choice, state) : null;
  const sheet = menu || choice ? { menu, choice } : null;
  // Le pied du volet, l'entrée verrouillée, la pastille rendue (applicateur tvOS).
  const { returnToPill } = useFilterSheetFocus(focus, choice ?? menu, choice ? menu : null, open?.entry ?? null);

  const openRef = useRef(open);
  openRef.current = open;
  const closedPill = useRef<LibraryFilterKey | null>(null);

  const openSheet = useCallback((key: LibraryFilterKey) => {
    const { state: current, model: m } = latest.current;
    const first = key === "filters" ? m.menu?.of(current) : m.choiceOf(key, current);
    if (!first) return;
    setOpen({ pill: key, menu: first.kind === "menu", choice: first.kind === "choice" ? key : null, entry: filterSheetEntryKey(first) });
    setCovering(true);
  }, []);

  const closeSheet = useCallback(() => {
    const current = openRef.current;
    if (!current) return;
    const { state: now, model: m } = latest.current;
    if (current.menu && current.choice && m.menu) {
      setOpen({ ...current, choice: null, entry: filterSheetEntryKey(m.menu.of(now), current.choice) });
      return;
    }
    closedPill.current = current.pill;
    setOpen(null);
  }, []);

  const onSheetApply = useCallback(() => {
    const current = openRef.current;
    if (!current) return;
    closedPill.current = current.pill;
    setOpen(null);
  }, []);

  const onSheetExited = useCallback(() => {
    const pill = closedPill.current;
    closedPill.current = null;
    setCovering(false);
    if (pill) returnToPill(pill);
  }, [returnToPill]);
  // Retour, un volet ouvert : le refermer (la Modal le reçoit, `onSheetClose`).
  useBackLayer("menu", open !== null, closeSheet);

  const onSheetOption = useCallback((filter: LibraryFilterKey, id: string) => {
    update((current) => latest.current.model.apply(current, filter, id));
    if (!isManyChoice(filter) || id === "all") closeSheet();
  }, [update, closeSheet]);

  const onSheetRow = useCallback((criterion: FilterCriterion) => {
    const { state: current, model: m } = latest.current;
    if (m.menu?.toggle(current, criterion)) {
      update((s) => latest.current.model.menu?.toggle(s, criterion) ?? s);
      return;
    }
    const list = m.choiceOf(criterion, current);
    if (list) setOpen((o) => (o ? { ...o, choice: criterion, entry: filterSheetEntryKey(list) } : o));
  }, [update]);

  const onSheetClear = useCallback(() => update((s) => latest.current.model.menu?.clear(s) ?? s), [update]);

  return { sheet, openSheet, closeSheet, onSheetExited, covering, onSheetOption, onSheetRow, onSheetClear, onSheetApply };
}
