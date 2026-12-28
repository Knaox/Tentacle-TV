import type { HomeSceneModel } from "@tentacle-tv/core/generated/HomeSceneModel";
import type { SceneTitle } from "@tentacle-tv/core/generated/SceneTitle";

/**
 * Les pages de la scène : les titres du bandeau, puis ceux de « Là où vous en étiez » qu'il ne montre pas. Toute fiche de la rangée a
 * donc sa page : la toucher y mène, comme au bureau, que le bandeau soit réglé sur la reprise ou sur « Pour vous ».
 */
export function scenePages({ titles, resume }: Pick<HomeSceneModel, "titles" | "resume">): SceneTitle[] {
  const shown = new Set(titles.map(({ id }) => id));
  return [...titles, ...resume.filter(({ id }) => !shown.has(id))];
}

/**
 * Est-ce encore le même bandeau ? Une relecture change l'ordre des reprises ou un titre sur cinq ; un AUTRE réglage (« Pour vous », « Au
 * hasard ») change tout, et la scène se remontre depuis le début : sinon elle gardait le titre d'avant, et le réglage semblait sans effet.
 */
export function sameBanner(before: Pick<HomeSceneModel, "titles" | "follows">, after: Pick<HomeSceneModel, "titles" | "follows">): boolean {
  if (before.follows !== after.follows) return false;
  const ids = new Set(before.titles.map(({ id }) => id));
  return after.follows || ids.size === 0 || after.titles.some(({ id }) => ids.has(id));
}

/** Le rang de la page choisie : son titre, où qu'une relecture l'ait mis ; parti, la page qui a pris sa place. */
export function pageOf(pages: readonly { id: string }[], chosen: { id: string | null; page: number }): number {
  const at = chosen.id === null ? -1 : pages.findIndex(({ id }) => id === chosen.id);
  return at >= 0 ? at : Math.min(chosen.page, Math.max(0, pages.length - 1));
}
