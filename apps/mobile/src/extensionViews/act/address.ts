/** L'adresse d'une vue : dans une route de l'app, et comme nom de l'image d'où elle s'ouvre. */
import type { Href } from "expo-router";
import type { ViewAction, ViewAddress, ViewDo, ViewState } from "../types";

export type OpenViewDo = Extract<ViewDo, { kind: "view" }>;

/** Un nom stable pour une vue : la même route et le même état, dans n'importe quel ordre. */
export function keyOfView({ pluginId, path, state }: ViewAddress): string {
  const pairs = Object.entries(state).filter(([, value]) => value !== "").sort(([a], [b]) => (a < b ? -1 : 1));
  return [pluginId, path, ...pairs.map(([key, value]) => `${key}=${value}`)].join("|");
}

/** `view:<clé>` : l'écran qu'ouvre cet élément part de son image, et y revient. */
export const originOfView = (address: ViewAddress): string => `view:${keyOfView(address)}`;

/** Un titre que la bibliothèque n'a pas : la page que lui donne une extension part de son affiche. */
export const originOfAbsent = (title: string): string => `view:${title}`;

/**
 * L'élément s'ouvre-t-il en grand, comme une fiche ? Oui s'il montre un titre, ou si c'est son ouverture ordinaire. Un
 * geste mis en avant (« Choisir les saisons ») garde la forme que l'extension lui donne : une feuille.
 */
export const leadsToPage = (action: ViewAction, subject: string | null): action is ViewAction & { do: OpenViewDo } =>
  action.do.kind === "view" && (subject !== null || action.tone === "quiet");

export const viewHref = (address: ViewAddress, zoom: boolean): Href => ({
  pathname: zoom ? "/plugin/title" : "/plugin/view",
  params: { key: keyOfView(address), plugin: address.pluginId, path: address.path, state: JSON.stringify(address.state) },
}) as unknown as Href;

/** `/recettes?plat=7` : le chemin d'une page, et son état. */
export function readHref(href: string): { path: string; state: ViewState } {
  const at = href.indexOf("?");
  if (at < 0) return { path: href, state: {} };
  return { path: href.slice(0, at), state: Object.fromEntries(new URLSearchParams(href.slice(at + 1)).entries()) };
}

/** L'état écrit dans une route ; abîmé : aucun. */
export function readState(raw: unknown): ViewState {
  if (typeof raw !== "string") return {};
  try {
    const value: unknown = JSON.parse(raw);
    return value && typeof value === "object" ? Object.fromEntries(Object.entries(value).filter((pair): pair is [string, string] => typeof pair[1] === "string")) : {};
  } catch {
    return {};
  }
}
