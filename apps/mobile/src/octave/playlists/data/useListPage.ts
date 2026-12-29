/**
 * Octave mobile — UNE LISTE DE TITRES (une playlist, « Titres likés ») : le moteur la rend entière, dans l'ordre du compte, ses
 * attentes et ses suggestions à leur place (`octave.listPage`). Chercher et filtrer ne lui demandent que des noms de rangées
 * (`octave.listShown`) ; trier et glisser rendent la page rangée avant que le serveur l'ait su. Ici : ce qui est tapé, le filtre
 * choisi, et l'image d'un glisser sous le doigt.
 */
import { useCallback, useMemo, useRef, useState } from "react";
import { useCoreGesture, useCoreQuery, type CoreQueryStatus } from "@tentacle-tv/api-client";
import type { OctaveListPage } from "@tentacle-tv/core/generated/octave/OctaveListPage";
import type { OctaveListRow } from "@tentacle-tv/core/generated/octave/OctaveListRow";
import type { MusicPlaylist, MusicTrack } from "@tentacle-tv/shared/music";

/** Une rangée du moteur, son titre dans la forme du contrat. */
export type ListRow = Omit<OctaveListRow, "track"> & { track: MusicTrack };
/** Pourquoi le glisser n'est pas possible. */
export type ReorderBlock = "search" | "filter" | "loading";

export interface ListReorder {
  block: ReorderBlock | null;
  onMove: (from: number, to: number) => void;
}

/** De quoi chercher, trier et filtrer ; `null` : ce serveur ne garde pas l'ordre des listes. */
export interface ListTools {
  query: string;
  setQuery: (query: string) => void;
  filter: string;
  filters: readonly string[];
  setFilter: (filter: string) => void;
  sort: string;
  direction: string;
  /** Les deux sens de ce tri, celui d'office d'abord ; vide : un ordre à soi n'en a pas. */
  directions: readonly string[];
  sorts: readonly string[];
  /** Sans `direction` : son sens d'office. */
  onSort: (sort: string, direction?: string) => void;
  /** Combien de titres sont montrés, sur combien. */
  count: number;
  total: number;
  block: ReorderBlock | null;
}

export interface ListData {
  status: CoreQueryStatus;
  page: OctaveListPage | undefined;
  /** La playlist, sans ses titres ; `null` : « Titres likés », ou pas encore là. */
  playlist: MusicPlaylist | null;
  /** Les rangées montrées, suggestions comprises. */
  rows: readonly ListRow[];
  /** Les titres de la liste, dans l'ordre de leur source. */
  tracks: readonly MusicTrack[];
  /** Ce que « garder sur l'appareil » garde. */
  kept: readonly MusicTrack[];
  tools: ListTools | null;
  reorder: ListReorder | null;
  /** Tout remontrer. */
  reset: () => void;
  reload: () => Promise<void>;
}

const NO_ROWS: readonly ListRow[] = [];
const NO_TRACKS: readonly MusicTrack[] = [];

export const listIntent = (key: string) => ({ domain: "octave", type: "listPage", key }) as const;

/** L'image d'un glisser : la rangée change de place parmi les titres, les suggestions gardent la leur. PUR. */
export function movedRows<Row extends { rowKey: string; suggestion?: unknown }>(rows: readonly Row[], rowKey: string, to: number): Row[] {
  const titles = rows.filter((row) => !row.suggestion);
  const from = titles.findIndex((row) => row.rowKey === rowKey);
  if (from < 0) return [...rows];
  titles.splice(Math.max(0, Math.min(to, titles.length - 1)), 0, ...titles.splice(from, 1));
  let next = 0;
  return rows.map((row) => (row.suggestion ? row : titles[next++]!));
}

/** La même page, ces rangées à la place des siennes : ses rangs les suivent, ceux d'une rangée partie s'en vont. */
function withRows(page: OctaveListPage, rows: OctaveListPage["rows"]): OctaveListPage {
  const at = new Map(rows.map((row, index) => [row.rowKey, index]));
  const follow = (ranks: readonly number[]) => ranks.flatMap((rank) => at.get(page.rows[rank]!.rowKey) ?? []);
  return { ...page, rows, natural: follow(page.natural), kept: follow(page.kept) };
}

/** Des rangées quittent l'image tout de suite. */
export const withoutRows = (page: OctaveListPage, gone: (row: OctaveListRow) => boolean): OctaveListPage => withRows(page, page.rows.filter((row) => !gone(row)));

export function useListPage(key: string): ListData {
  const intent = useMemo(() => listIntent(key), [key]);
  const asked = useCoreQuery(intent);
  const page = asked.data;
  const [query, setQuery] = useState("");
  const [filter, setFilter] = useState("all");
  const narrowed = query.trim() !== "" || filter !== "all";
  const answer = useCoreQuery(narrowed && page ? { domain: "octave", type: "listShown", key, query, filter } : null).data;
  // Entre deux frappes, la liste d'avant reste : jamais un trou.
  const last = useRef(answer);
  if (answer || !narrowed) last.current = answer;
  const shown = narrowed ? last.current : undefined;

  const all = (page?.rows as unknown as readonly ListRow[] | undefined) ?? NO_ROWS;
  const rows = useMemo(() => {
    if (!shown) return all;
    const byKey = new Map(all.map((row) => [row.rowKey, row]));
    return shown.rows.flatMap((rowKey) => byKey.get(rowKey) ?? []);
  }, [all, shown]);
  const picked = (ranks: readonly number[] | undefined) => (ranks ? ranks.flatMap((rank) => all[rank]?.track ?? []) : NO_TRACKS);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const tracks = useMemo(() => picked(page?.natural), [page]);
  // eslint-disable-next-line react-hooks/exhaustive-deps
  const kept = useMemo(() => picked(page?.kept), [page]);

  const { run: sortBy } = useCoreGesture({
    ask: ({ sort, direction }: { sort: string; direction?: string }) => ({ domain: "octave", type: "listSortBy", key, sort, direction }) as const,
    show: ({ sort, direction }, cache) => cache.patch(intent, (known) => ({ ...known, sort, direction: direction ?? known.direction })),
  });
  const { run: move } = useCoreGesture({
    ask: ({ rowKey, to }: { rowKey: string; to: number }) => ({ domain: "octave", type: "listMoveRow", key, rowKey, to }) as const,
    show: ({ rowKey, to }, cache) => cache.patch(intent, (known) => ({ ...withRows(known, movedRows(known.rows, rowKey, to)), sort: "custom", directions: [] })),
  });

  const applied = shown?.filter ?? filter;
  const block: ReorderBlock | null = (shown?.block as ReorderBlock | null | undefined) ?? (page && !page.complete ? "loading" : null);
  const onMove = useCallback((from: number, to: number) => {
    const row = rows[from];
    if (row && block === null) void move({ rowKey: row.rowKey, to });
  }, [block, move, rows]);
  const onSort = useCallback((sort: string, direction?: string) => void sortBy({ sort, direction }), [sortBy]);
  const reset = useCallback(() => {
    setQuery("");
    setFilter("all");
  }, []);
  const ordered = page?.ordered === true;
  const count = shown?.count ?? tracks.length;
  const total = tracks.length;
  const tools = useMemo<ListTools | null>(() => (page && ordered ? {
    query, setQuery, filter: applied, filters: page.filters, setFilter, sort: page.sort, direction: page.direction, directions: page.directions, sorts: page.sorts, onSort, count, total, block,
  } : null), [applied, block, count, onSort, ordered, page, query, total]);
  const reorder = useMemo(() => (ordered ? { block, onMove } : null), [block, onMove, ordered]);
  return {
    status: asked.status,
    page,
    playlist: (page?.playlist as unknown as MusicPlaylist | null | undefined) ?? null,
    rows,
    tracks,
    kept,
    tools,
    reorder,
    reset,
    reload: asked.reload,
  };
}
