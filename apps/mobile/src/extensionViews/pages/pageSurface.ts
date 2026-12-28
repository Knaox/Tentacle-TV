/**
 * QUOI MONTRER POUR UNE PAGE D'EXTENSION : la page que l'app dessine, l'attente, ce qui ne va pas, ou la page web d'avant. Règle
 * pure, la même pour l'onglet, un lien, une notification et une fiche.
 *
 * La page web ne s'ouvre que si c'est ÉTABLI : le serveur a répondu qu'il ne relaie pas les vues, ou que cette extension n'en
 * sert pas. Un serveur lent ou muet n'a rien dit : on attend, on ne devine pas.
 */
import type { ViewPage } from "../types";

export interface KnownPages {
  pages: readonly ViewPage[];
  /** Le serveur a répondu : une page qui n'est pas dans la liste n'est pas à nous. */
  established: boolean;
  /** Le code du refus, tant que rien n'est établi ; `null` : on attend encore. */
  trouble: string | null;
}

export interface PagesHeard {
  /** Ce binaire n'a pas le moteur, ou il n'a pas démarré : aucune vue ne se dessinera. */
  noEngine: boolean;
  /** La liste que le serveur vient de dire. */
  fresh: readonly ViewPage[] | undefined;
  /** Pourquoi il ne l'a pas dite. */
  refused: string | null;
  /** Celle que l'appareil a gardée : elle montre une page, elle ne prouve jamais une absence. */
  kept: readonly ViewPage[] | undefined;
}

const NONE: readonly ViewPage[] = [];
const ours = (pages: readonly ViewPage[]): readonly ViewPage[] => pages.filter(({ admin }) => !admin);

export function knownPages({ noEngine, fresh, refused, kept }: PagesHeard): KnownPages {
  if (noEngine) return { pages: NONE, established: true, trouble: null };
  if (fresh) return { pages: ours(fresh), established: true, trouble: null };
  return { pages: ours(kept ?? NONE), established: false, trouble: refused };
}

export type PageSurface = { kind: "native"; page: ViewPage } | { kind: "waiting" } | { kind: "trouble"; code: string } | { kind: "web" };

/** `nav` : la route de la page ; `null` : la première de l'extension. */
export const nativePageOf = (pages: readonly ViewPage[], pluginId: string, nav: string | null): ViewPage | undefined =>
  pages.find((page) => page.pluginId === pluginId && (nav === null || page.nav === nav));

export function surfaceOf(known: KnownPages, pluginId: string, nav: string | null): PageSurface {
  const page = nativePageOf(known.pages, pluginId, nav);
  if (page) return { kind: "native", page };
  if (known.established) return { kind: "web" };
  return known.trouble === null ? { kind: "waiting" } : { kind: "trouble", code: known.trouble };
}
