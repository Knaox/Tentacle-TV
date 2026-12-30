import { useCallback, useMemo, useRef, type ReactNode } from "react";
import type { MediaItem } from "@tentacle-tv/shared";
import { cardPressOf, holdPanelOf } from "@tentacle-tv/tv-core";
import { useTVCardActions } from "../../components/cards/actions/useTVCardActions";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { useOpenDetail } from "../detail/useOpenDetail";

export interface RowCardActions {
  /** Une rangée dit ses titres : les gestes de ses cartes les retrouvent. */
  register: (items: readonly MediaItem[]) => void;
  onPressCard: (card: Pick<CardModel, "id">) => void;
  onLongPressCard: (card: Pick<CardModel, "id">) => void;
  /** La feuille d'actions de l'appui long, à rendre dans l'écran. */
  sheet: ReactNode;
}

/**
 * Les gestes des cartes d'une page EN RANGÉES (bibliothèque, Ma liste, Mes
 * favoris) — ceux de la grille d'avant (`usePosterGrid`) : OK ouvre la fiche
 * (la suite de fiches, `useOpenDetail`), l'appui maintenu la feuille
 * d'actions — selon les règles des cartes (`cardPressOf`, `holdPanelOf`,
 * surface « grid »). Chaque
 * rangée charge SES titres : elle les inscrit ici (`register`), les gestes,
 * stables, les y lisent au moment du geste.
 */
export function useRowCardActions(): RowCardActions {
  const { openTitle } = useOpenDetail();
  const byId = useRef(new Map<string, MediaItem>());
  const { openPoster, sheet } = useTVCardActions();
  const register = useCallback((items: readonly MediaItem[]) => {
    for (const item of items) byId.current.set(item.Id, item);
  }, []);
  const onPressCard = useCallback((card: Pick<CardModel, "id">) => {
    if (cardPressOf({ surface: "grid" }) === "detail") openTitle(byId.current.get(card.id) ?? { Id: card.id });
  }, [openTitle]);
  const onLongPressCard = useCallback((card: Pick<CardModel, "id">) => {
    const item = byId.current.get(card.id);
    if (item && holdPanelOf({ surface: "grid" })?.kind === "media") openPoster(item);
  }, [openPoster]);
  return useMemo(
    () => ({ register, onPressCard, onLongPressCard, sheet }),
    [register, onPressCard, onLongPressCard, sheet],
  );
}
