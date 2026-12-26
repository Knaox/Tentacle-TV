import { useEffect, useMemo, useState, useSyncExternalStore } from "react";

import { faceOfLook } from "./fromLook";
import { followLooks, type LookAsk, type LookSource } from "./lookChain";
import type { SkinFace } from "./roles";

/**
 * LES COULEURS D'UN TITRE, pour un écran : `useLook({ id, pictures })` rend la peau à donner à `SkinProvider`, d'abord
 * celle qu'on connaît, puis la bonne. Le moteur et la lecture des pixels se branchent UNE fois, au démarrage
 * (`setLookSource`) ; sans eux, l'écran reste en « Encre ».
 */
export interface TitleLook extends LookAsk {
  /** Ce qui distingue ce titre : son identifiant. */
  id: string;
}

let source: LookSource | null = null;
/** Change quand le moteur se branche, ou quand le thème ou la façon choisis par le profil changent. */
let version = 0;
const watchers = new Set<() => void>();
/** Les peaux déjà vues, les plus récentes à la fin : rouvrir une fiche la montre tout de suite à ses couleurs. */
const known = new Map<string, SkinFace>();
const KEPT = 80;

function renew(): void {
  version += 1;
  known.clear();
  watchers.forEach((tell) => tell());
}

/** Une fois, au démarrage. */
export function setLookSource(next: LookSource | null): void {
  source = next;
  renew();
}

/** Le thème ou la façon ont changé (`appearance.choose`) : tout se redemande, les écrans montrés aussi. */
export const forgetLooks = renew;

function remember(key: string, face: SkinFace): void {
  known.delete(key);
  known.set(key, face);
  if (known.size > KEPT) known.delete(known.keys().next().value!);
}

const watch = (tell: () => void) => { watchers.add(tell); return () => { watchers.delete(tell); }; };
const keyOf = ({ id, place = "page" }: TitleLook) => `${place}:${id}`;

/** Plusieurs titres d'un coup, dans l'ordre : les scènes de l'accueil, avant qu'on les glisse. `null` : pas encore toutes connues. */
export function useLooks(titles: readonly TitleLook[]): SkinFace[] | null {
  const now = useSyncExternalStore(watch, () => version);
  // L'écran refait sa liste à chaque rendu : c'est son CONTENU qui compte.
  const asked = JSON.stringify(titles.map(({ id, place, pictures }) => ({ id, place, pictures })));
  const [, redraw] = useState(0);
  useEffect(() => {
    const list = JSON.parse(asked) as TitleLook[];
    if (!source || list.length === 0) return undefined;
    return followLooks(source, list.map(({ place, pictures }) => ({ place, pictures })), (looks) => {
      list.forEach((title, i) => {
        const look = looks[i];
        // Une peau provisoire (l'image traîne) porte un autre nom que la bonne : la bonne la remplacera en fondu.
        if (look) remember(keyOf(title), faceOfLook(`${keyOf(title)}:${now}${look.wants.length > 0 ? "~" : ""}`, look));
      });
      redraw((n) => n + 1);
    });
  }, [asked, now]);
  const faces = titles.map((title) => known.get(keyOf(title)));
  const signature = faces.map((face) => face?.id ?? "").join();
  // eslint-disable-next-line react-hooks/exhaustive-deps -- la même suite de peaux rend le même tableau
  return useMemo(() => (faces.every(Boolean) ? (faces as SkinFace[]) : null), [signature]);
}

/** Un titre, ou le thème seul (`{ id: "" }`). `undefined` : rien à porter encore, `SkinProvider` garde ce qu'il a. */
export function useLook(title: TitleLook): SkinFace | undefined {
  return useLooks([title])?.[0];
}
