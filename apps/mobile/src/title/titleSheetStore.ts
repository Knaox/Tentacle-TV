/**
 * LA FEUILLE D'APPUI LONG : l'ouvrir de n'importe où, par une fonction. Un magasin de module, sans crochet ni contexte :
 * une carte mémoïsée la reçoit telle quelle. Elle est dessinée une fois pour toute l'app (`TitleSheetHost`).
 */
import { useSyncExternalStore, type ReactNode } from "react";
import type { SkinFace } from "@/kit";

/** Ce que la carte sait déjà : la feuille le montre tout de suite, le moteur dit le reste. */
interface CardFace {
  title: string;
  /** La ligne sous le titre, écrite. Absente : l'année, la durée et le genre que le moteur rend. */
  note?: string;
  poster?: string | null;
  /** La peau de la fiche qui l'ouvre. Absente : la feuille prend les couleurs de l'affiche. */
  skin?: SkinFace;
  /** « Pourquoi ce titre » : la phrase, prête. */
  why?: ReactNode;
  /** « Ne plus me proposer » : le geste n'existe que donné. La feuille se referme ensuite. */
  onDismiss?: () => void;
  /** La feuille a fini de partir : c'est là qu'une rangée retire le titre qu'on vient de juger. */
  onClosed?: () => void;
}

/** Un titre de la bibliothèque : film, série, saison, épisode, collection. */
export interface LibraryTitle extends CardFace {
  id: string;
  /** Ouverte depuis la fiche de ce titre : elle n'offre pas d'y aller. */
  onFiche?: boolean;
  /** Mener ailleurs que chez soi (`openPlayer`, `/media/<id>`). */
  play?: (itemId: string) => void;
  open?: (itemId: string) => void;
  /** Il vient d'être supprimé de la bibliothèque : sa fiche se referme. */
  onDeleted?: () => void;
}

/** Un titre gardé, lu sur le disque : rien ne se demande au serveur, seul « vu » se bascule. */
export interface KeptTitle extends CardFace {
  id: string;
  kept: {
    resume: boolean;
    watched: boolean;
    onWatched: (on: boolean) => void;
    play: () => void;
    open?: () => void;
    manage?: () => void;
  };
}

/** Un titre que la bibliothèque n'a pas : le demander, le mettre de côté pour son arrivée, le noter. */
export interface AbsentTitle extends CardFace {
  /** Sa clé TMDB : « movie:603 », « tv:1399 ». */
  key: string;
  year?: number | null;
}

export type TitleSheetAsk = LibraryTitle | KeptTitle | AbsentTitle;

export const isAbsent = (ask: TitleSheetAsk): ask is AbsentTitle => "key" in ask;
export const isKept = (ask: TitleSheetAsk): ask is KeptTitle => "kept" in ask;

let current: TitleSheetAsk | null = null;
const listeners = new Set<() => void>();
const tell = () => listeners.forEach((listener) => listener());

export function openTitleSheet(ask: TitleSheetAsk): void {
  current = ask;
  tell();
}

export function closeTitleSheet(): void {
  if (current === null) return;
  current = null;
  tell();
}

const subscribe = (listener: () => void) => { listeners.add(listener); return () => { listeners.delete(listener); }; };
const read = () => current;

export const useTitleSheetAsk = (): TitleSheetAsk | null => useSyncExternalStore(subscribe, read, read);
