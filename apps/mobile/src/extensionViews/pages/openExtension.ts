/** Ouvrir une page d'extension, d'où que ce soit : par sa route (`/recettes?plat=7`), ou un titre que la bibliothèque n'a pas. */
import type { useRouter } from "expo-router";
import type { useGoToRoot } from "@/kit/shell";
import { keyOfView, originOfAbsent, readHref } from "../act/address";
import { sow, type Seed } from "../act/seeds";

type Router = ReturnType<typeof useRouter>;

/** Une adresse d'app qu'une vue désigne : la page de l'extension est un onglet, on y va dans l'état demandé. */
export function openExtensionHref({ goToRoot }: { router: Router; goToRoot: ReturnType<typeof useGoToRoot> }, nav: string, params: Record<string, string>): void {
  // L’état voyage en JSON (`asked` : la navigation garde `state` pour elle) ; une question (`?a=b&c=d`) y perdrait une couche d'encodage, et « a&b » serait coupé en deux.
  const asked = Object.keys(params).length > 0;
  goToRoot({ pathname: "/extensions", params: { nav, ...(asked ? { asked: JSON.stringify(params), at: String(Date.now()) } : {}) } } as never);
}

/** Le nom d'une page chez une extension, d'où part l'image d'une carte. */
const keyOfHref = (pluginId: string, href: string) => keyOfView({ pluginId, ...readHref(href) });
export const originOfHref = (pluginId: string, href: string): string => originOfAbsent(keyOfHref(pluginId, href));

/**
 * Un lien vers une page d'extension. Avec une question (`?…`), il désigne UN élément : il s'ouvre comme une fiche, son
 * affiche grandit. Sans, c'est la page elle-même.
 */
export function openExtensionLink(router: Router, pluginId: string, href: string, seed?: Seed): void {
  const { path, state } = readHref(href);
  if (!href.includes("?")) { router.push({ pathname: "/plugin/[pluginId]", params: { pluginId, path } }); return; }
  const key = keyOfHref(pluginId, href);
  if (seed) sow(key, seed);
  router.push({ pathname: "/plugin/title", params: { key, plugin: pluginId, page: path, state: JSON.stringify(state) } } as never);
}

/** Un titre absent de la bibliothèque (« movie:603 ») : la page que lui donne l'extension qui le connaît. */
export function openAbsentTitle(router: Router, title: string, seed?: Seed): void {
  if (seed) sow(title, seed);
  router.push({ pathname: "/plugin/title", params: { key: title, title } } as never);
}
