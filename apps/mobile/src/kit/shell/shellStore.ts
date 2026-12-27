/**
 * L'état de la coquille, hors de React : la barre repliée, la recherche, le mini-lecteur, la colonne. Un
 * magasin, pas un contexte : ce qui change ici ne redessine que ce qui le lit.
 */
import { useEffect, useSyncExternalStore, type ComponentType, type ReactNode } from "react";
import type { SkinFace } from "../theme";
import type { ColumnSection } from "./column/SideColumn";
import type { ShellTabs } from "./shellTypes";

export type MiniLayout = "bar" | "folded" | "column" | "columnThin";
export interface MiniPlayerProps { layout: MiniLayout }

/** Ce qu'Octave dit de lui à la coquille : ses onglets (ce compte), et sa colonne sur tablette. */
export interface MusicShell {
  tabs: ShellTabs;
  column: { sections: ColumnSection[]; foot: (thin: boolean) => ReactNode };
  /** Son apparence, quand elle n'est pas celle de l'app : la barre et la colonne la portent aussi. */
  Appearance: ComponentType<{ children: ReactNode }>;
}

export interface ShellState {
  folded: boolean;
  music: MusicShell | null;
  /** Le texte du champ de la barre. */
  query: string;
  /** Celui de la musique, qui garde le sien ; et sa page, qui l'écoute : elle propose en tapant, et cherche une fois validé. */
  musicQuery: string;
  musicField: { onText: (text: string) => void; onSubmit: () => void } | null;
  /** Le mini-lecteur de l'app, et s'il a quelque chose à montrer. */
  mini: ComponentType<MiniPlayerProps> | null;
  miniShown: boolean;
  /** iPad : la colonne dépliée par-dessus la page (debout), ou repliée par choix (couché). */
  columnOpen: boolean;
  columnThin: boolean;
  /** Les couleurs de chaque onglet qui en a (un film) : le voile de l'en-tête se fond dans la page, pas dans l'app. */
  faces: Readonly<Record<string, SkinFace | undefined>>;
}

let state: ShellState = { folded: false, music: null, query: "", musicQuery: "", musicField: null, mini: null, miniShown: false, columnOpen: false, columnThin: false, faces: {} };
const listeners = new Set<() => void>();

export function shellState(): ShellState {
  return state;
}

export function setShell(change: Partial<ShellState>): void {
  const keys = Object.keys(change) as (keyof ShellState)[];
  if (keys.every((key) => Object.is(state[key], change[key]))) return;
  state = { ...state, ...change };
  listeners.forEach((notify) => notify());
}

function subscribe(notify: () => void): () => void {
  listeners.add(notify);
  return () => { listeners.delete(notify); };
}

export function useShell<T>(read: (state: ShellState) => T): T {
  return useSyncExternalStore(subscribe, () => read(state), () => read(state));
}

/** Un onglet dit ses couleurs à l'en-tête posé au-dessus de lui. */
export function useHeaderFace(tab: string, face: SkinFace | undefined): void {
  useEffect(() => { if (state.faces[tab] !== face) setShell({ faces: { ...state.faces, [tab]: face } }); }, [tab, face]);
}

// --- L'onglet retouché : la page remonte en haut.
const again = new Set<() => void>();

export function tabAgain(): void {
  again.forEach((tell) => tell());
}

export function onTabAgain(tell: () => void): () => void {
  again.add(tell);
  return () => { again.delete(tell); };
}
