/**
 * QUOI MONTRER POUR UNE PAGE D'EXTENSION : la page que l'app dessine, l'attente, ce qui ne va pas, ou la page web d'avant. Règle
 * pure, la même pour l'onglet, un lien, une notification et une fiche.
 *
 * La page web ne s'ouvre que si c'est ÉTABLI : le serveur a répondu qu'il ne relaie pas les vues, ou que cette extension n'en
 * sert pas. Un serveur lent ou muet n'a rien dit : on attend, on ne devine pas.
 */
import type { ExtensionList } from "@tentacle-tv/core/generated/ExtensionList";
import type { ViewPage } from "../types";

export interface KnownExtensions {
  /** Ce que le serveur dit ; à défaut, ce que l'appareil a gardé ; à défaut, rien. */
  list: ExtensionList;
  /** Le serveur a répondu : une page que la liste ne donne pas en vue n'est pas à nous. */
  established: boolean;
  /** Le code du refus, tant que rien n'est établi ; `null` : on attend encore. */
  trouble: string | null;
}

export interface ListHeard {
  /** Ce binaire n'a pas le moteur, ou il n'a pas démarré : il n'y aura pas d'extension. */
  noEngine: boolean;
  /** La liste que le serveur vient de dire. */
  fresh: ExtensionList | undefined;
  /** Pourquoi il ne l'a pas dite. */
  refused: string | null;
  /** Celle que l'appareil a gardée : elle montre une page, elle ne prouve jamais une absence. */
  kept: ExtensionList | null | undefined;
}

const NONE: ExtensionList = { established: false, tab: { visible: false, label: null, icon: null, many: false }, plugins: [], pages: [], webCode: [], titles: null };

export function knownList({ noEngine, fresh, refused, kept }: ListHeard): KnownExtensions {
  if (noEngine) return { list: NONE, established: true, trouble: null };
  if (fresh) return { list: fresh, established: fresh.established, trouble: null };
  return { list: kept ?? NONE, established: false, trouble: refused };
}

export type PageSurface = { kind: "native"; page: ViewPage } | { kind: "waiting" } | { kind: "trouble"; code: string } | { kind: "web" };

/** `nav` : la route de la page ; `null` : la première que l'extension sert en vue. */
export function surfaceOf({ list, established, trouble }: KnownExtensions, pluginId: string, nav: string | null): PageSurface {
  const page = list.pages.find((one) => one.pluginId === pluginId && one.view !== null && (nav === null || one.path === nav))?.view;
  if (page) return { kind: "native", page };
  if (established) return { kind: "web" };
  return trouble === null ? { kind: "waiting" } : { kind: "trouble", code: trouble };
}
