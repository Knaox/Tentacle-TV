import { useEffect, useMemo, useState } from "react";

/**
 * L'INSTANT QUITTÉ d'un titre commencé : une case d'une planche de vignettes, telle que le moteur la rend. Le kit ne sait que la
 * montrer ; qui la découpe se branche UNE fois, au démarrage (`setStillSource`). Sans lui, les cartes gardent leur image.
 */
export interface StillFrame {
  url: string;
  columns: number;
  rows: number;
  col: number;
  row: number;
}

export interface StillSource {
  /** Déjà découpée : son fichier, tout de suite. */
  known: (frame: StillFrame) => string | null;
  /** La découpe, à son tour ; `null` : elle ne viendra pas. `stop` : la carte n'est plus là, inutile de commencer. */
  cut: (frame: StillFrame) => { done: Promise<string | null>; stop: () => void };
}

let source: StillSource | null = null;

export function setStillSource(next: StillSource | null): void {
  source = next;
}

export interface Still {
  uri: string | null;
  /** Elle était là au premier dessin : l'image du titre n'a pas à se charger dessous. */
  ready: boolean;
}

/** L'image de cet instant ; `uri` nul tant qu'elle n'est pas là, ou si la planche ne vient pas. `near` : la carte se voit, ou presque ; avant, rien ne se lit. */
export function useStill(frame: StillFrame, near = true): Still {
  // L'adresse porte un jeton qui change : la case est la même.
  const key = `${frame.url.split("?")[0]}#${frame.col},${frame.row}`;
  // eslint-disable-next-line react-hooks/exhaustive-deps -- la case, pas l'objet qui la décrit
  const known = useMemo(() => source?.known(frame) ?? null, [key]);
  const [cut, setCut] = useState<{ key: string; uri: string } | null>(null);
  useEffect(() => {
    if (!near || known || !source) return undefined;
    let left = false;
    const { done, stop } = source.cut(frame);
    void done.then((uri) => { if (uri && !left) setCut({ key, uri }); });
    return () => { left = true; stop(); };
  // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key, known, near]);
  return { uri: known ?? (cut?.key === key ? cut.uri : null), ready: known !== null };
}
