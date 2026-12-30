import { useEffect, useMemo, useState } from "react";
import { rainbowOrder, toneOf, type Tone } from "@tentacle-tv/tv-core";
import type { WholeLibraryTitle } from "@tentacle-tv/api-client";
import { sampleBlurHash } from "../../redesign/color/artworkPalette";

/** Combien d'affiches se lisent d'affilée avant de rendre la main : quelques millisecondes. */
const LOT = 40;

/** Le ton de chaque empreinte, une fois pour toutes : rouvrir une bibliothèque la range d'un coup. */
const tones = new Map<string, Tone | null>();

export const posterHashOf = (item: WholeLibraryTitle): string | undefined => {
  const hashes = item.ImageBlurHashes?.Primary;
  return hashes ? Object.values(hashes)[0] : undefined;
};

function learn(hash: string | undefined): void {
  if (hash && !tones.has(hash)) tones.set(hash, toneOf(sampleBlurHash(hash)));
}

const unknown = (items: readonly WholeLibraryTitle[]) => items.map(posterHashOf).filter((hash): hash is string => !!hash && !tones.has(hash));

/**
 * Les titres d'une bibliothèque en ARC-EN-CIEL (tv-core `library/colorTone`),
 * d'après l'empreinte que Jellyfin joint à chaque affiche : aucune image à lire.
 * Mille empreintes ne se lisent pas d'un trait : par lots, la main rendue entre
 * deux. `null` tant que tout n'est pas lu — le mur n'arrive qu'une fois rangé,
 * rien ne bouge sous les yeux.
 */
export function useColorOrder(items: readonly WholeLibraryTitle[] | undefined): readonly WholeLibraryTitle[] | null {
  const ready = useMemo(() => items !== undefined && unknown(items).length === 0, [items]);
  const [done, setDone] = useState<readonly WholeLibraryTitle[] | null>(null);
  useEffect(() => {
    if (!items || ready) return undefined;
    const todo = unknown(items);
    let at = 0;
    let timer: ReturnType<typeof setTimeout>;
    const step = () => {
      for (const end = Math.min(todo.length, at + LOT); at < end; at++) learn(todo[at]);
      if (at < todo.length) timer = setTimeout(step, 0);
      else setDone(items);
    };
    timer = setTimeout(step, 0);
    return () => clearTimeout(timer);
  }, [items, ready]);
  const known = ready || (items !== undefined && done === items);
  return useMemo(() => {
    if (!items || !known) return null;
    const order = rainbowOrder(items.map((item) => tones.get(posterHashOf(item) ?? "") ?? null));
    return order.map((at) => items[at]);
  }, [items, known]);
}
