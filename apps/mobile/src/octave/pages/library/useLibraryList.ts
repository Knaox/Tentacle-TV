/**
 * Octave mobile — un rayon de la bibliothèque, page après page, tel que le moteur le range (`octave.libraryView`) ; et le geste
 * d'ordre (`octave.shelfMove`), montré sous le doigt avant sa réponse.
 */
import { useCallback, useMemo } from "react";
import { useCoreGesture, useCorePages } from "@tentacle-tv/api-client";
import type { CollectionSheetShelf } from "../../collections/collectionSheetStore";
import type { LibraryAlbumSort } from "../../settings/octaveSettings";
import { itemsOf, movedTo, type LibraryItem, type LibrarySectionId } from "./libraryRows";
import type { LibraryTab } from "./libraryTabs";

export interface LibraryShelfList {
  favorites: LibraryItem[];
  rest: LibraryItem[];
  /** Cette section se range-t-elle à la main, maintenant ? */
  canReorder: (section: LibrarySectionId) => boolean;
  move: (key: string, to: number) => void;
  /** Ce que la feuille d'un élément sait de son rang. */
  shelf: CollectionSheetShelf;
  pending: boolean;
  /** Lu, et vide. */
  none: boolean;
  failed: boolean;
  loadingMore: boolean;
  more: () => void;
  reload: () => void;
}

const UNORDERED = { favorites: false, rest: false, offline: false };

export function useLibraryList(tab: LibraryTab, sort: LibraryAlbumSort, offline: boolean): LibraryShelfList {
  const ask = useCallback((cursor: string | null) => ({
    domain: "octave", type: "libraryView", tab, ...(tab === "albums" ? { sort } : null), ...(cursor === null ? null : { cursor }),
  }) as const, [tab, sort]);
  const { pages, status, more, loadingMore, reload } = useCorePages(ask, { first: null as string | null, next: (page) => page.cursor });
  const favorites = useMemo(() => itemsOf(pages.map((page) => page.favorites)), [pages]);
  const rest = useMemo(() => itemsOf(pages.map((page) => page.rest)), [pages]);
  const ordered = pages[0]?.ordered ?? UNORDERED;

  const { run } = useCoreGesture({
    ask: ({ key, to }: { key: string; to: number }) => ({ domain: "octave", type: "shelfMove", section: tab, key, to }) as const,
    show: ({ key, to }, cache) => cache.patch(ask(null), (page) => ({ ...page, favorites: movedTo(page.favorites, key, to), rest: movedTo(page.rest, key, to) })),
  });
  const move = useCallback((key: string, to: number) => void run({ key, to }), [run]);

  const canReorder = useCallback(
    (section: LibrarySectionId) => ordered[section] && (section === "favorites" ? favorites : rest).length > 1 && (ordered.offline || !offline),
    [favorites, offline, ordered, rest],
  );
  const shelf = useMemo<CollectionSheetShelf>(() => {
    const sectionOf = (key: string): LibrarySectionId | null =>
      favorites.some((item) => item.key === key) ? "favorites" : rest.some((item) => item.key === key) ? "rest" : null;
    const shown = (key: string) => (sectionOf(key) === "favorites" ? favorites : rest);
    return {
      ordered: (key) => { const section = sectionOf(key); return section !== null && ordered[section]; },
      atTop: (key) => shown(key).findIndex((item) => item.key === key) <= 0,
      canReorder: (key) => shown(key).length > 1,
      moveToTop: (key) => move(key, 0),
    };
  }, [favorites, move, ordered, rest]);

  const empty = favorites.length + rest.length === 0;
  return {
    favorites, rest, canReorder, move, shelf, loadingMore, more,
    pending: status === "loading", failed: status === "refused", none: status === "ready" && empty, reload: useCallback(() => void reload(), [reload]),
  };
}
