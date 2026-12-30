import { i18n } from "@tentacle-tv/shared";
import { frenchSpaces } from "../redesign/text/frenchSpaces";

/**
 * La typographie des phrases de la TV : l'apostrophe courbe (« l’app »), et la
 * ponctuation française qui ne passe jamais seule à la ligne. Une seule règle, à
 * la sortie des traductions : les fichiers de textes, partagés avec les autres
 * apps, s'écrivent au clavier.
 */
const NAME = "tvTypography";

/** Les phrases déjà composées : la même revient à chaque rendu. */
const composed = new Map<string, string>();
const KEPT = 2000;

export function typeset(text: string): string {
  const known = composed.get(text);
  if (known !== undefined) return known;
  const next = frenchSpaces(text.replace(/'/g, "\u2019"));
  if (composed.size >= KEPT) composed.clear();
  composed.set(text, next);
  return next;
}

/** À appeler une fois, juste après `initI18n`. */
export function installTvTypography(): void {
  i18n.use({ type: "postProcessor" as const, name: NAME, process: (value: unknown) => (typeof value === "string" ? typeset(value) : value) as string });
  i18n.options.postProcess = [NAME];
}
