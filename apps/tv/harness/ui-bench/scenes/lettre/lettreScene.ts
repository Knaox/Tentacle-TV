import type { ReactElement } from "react";
import { DEMO, demoImagesOf } from "../../data/demo/demoData";
import type { BenchData } from "../../data/benchData";
import type { BenchScene } from "../types";

/**
 * Une page de l'artefact au banc : `lettre("fiche-film", "Une fiche", { … })`
 * donne la scène `lettre/fiche-film`, que `cabine.sh --compare fiche-film` pose
 * à côté de `reference-posee/29-fiche-film.png`. L'identifiant est celui de
 * l'artefact (`js/pages-*.js`), à la lettre.
 */
export interface LettrePage {
  /** L'élément focalisé sur la page de l'artefact, d'abord ; d'autres à passer en revue, ensuite. */
  focus: string | readonly string[];
  /** Les titres dont les images se préchargent. */
  titles?: readonly string[];
  /** D'autres images à précharger, par leur adresse. */
  images?: readonly string[];
  settleMs?: number;
  render: (demo: BenchData) => ReactElement;
}

export function lettre(id: string, label: string, page: LettrePage): BenchScene {
  return {
    id: `lettre/${id}`,
    group: "À la lettre",
    label,
    focusKeys: typeof page.focus === "string" ? [page.focus] : [...page.focus],
    settleMs: page.settleMs ?? 1200,
    images: () => [...demoImagesOf(page.titles ?? []), ...(page.images ?? [])],
    render: () => page.render(DEMO),
  };
}
