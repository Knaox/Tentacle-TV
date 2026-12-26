/**
 * MA LISTE ou MES FAVORIS, tels que leur page les montre. Le moteur lit la liste entière, la filtre, la trie et dit ce que
 * chaque ligne écrit. Un filtre qui change garde la liste d'avant à l'écran jusqu'à la suivante ; un titre retiré part tout
 * de suite, et revient si le geste est refusé.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { askOrRefuse, useCoreQuery } from "@tentacle-tv/api-client";
import type { CardImageSizes } from "@tentacle-tv/core/generated/CardImageSizes";
import type { FavoritesGroupMode } from "@tentacle-tv/core/generated/FavoritesGroupMode";
import type { LibraryListPresence } from "@tentacle-tv/core/generated/LibraryListPresence";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { UserList } from "@tentacle-tv/core/generated/UserList";
import type { WallList } from "@tentacle-tv/core/generated/WallList";
import { useBrowse, type Browse } from "@/components/filters/useBrowse";

export type ListKind = "all" | "Movie" | "Series";
export type ListStage = "all" | "new" | "inProgress" | "watched";

export interface ListPage {
  list: UserList;
  status: "loading" | "ready" | "refused";
  data: WallList | undefined;
  /** Les titres montrés : la liste, moins ce qu'on vient d'en retirer. */
  tiles: readonly TitleTile[];
  browse: Browse;
  kind: ListKind;
  setKind: (kind: ListKind) => void;
  stage: ListStage;
  setStage: (stage: ListStage) => void;
  group: FavoritesGroupMode;
  setGroup: (group: FavoritesGroupMode) => void;
  presence: LibraryListPresence;
  setPresence: (presence: LibraryListPresence) => void;
  reload: () => Promise<unknown>;
  /** Retire ces titres ; faux : le geste a été refusé, ils sont revenus. */
  remove: (tiles: readonly TitleTile[]) => Promise<boolean>;
  restore: (tiles: readonly TitleTile[]) => Promise<boolean>;
}

const NONE: TitleTile[] = [];

export function useListPage(list: UserList, imageSizes: CardImageSizes): ListPage {
  const browse = useBrowse();
  const [kind, setKind] = useState<ListKind>("all");
  const [stage, setStage] = useState<ListStage>("all");
  const [group, setGroup] = useState<FavoritesGroupMode>("none");
  const [presence, setPresence] = useState<LibraryListPresence>("all");
  const { state } = browse;
  const asked = useCoreQuery(state ? { domain: "library", type: "wallList", list, state, kind, stage, group, presence, imageSizes } : null);
  const last = useRef<WallList | undefined>(undefined);
  useEffect(() => { if (asked.data) last.current = asked.data; }, [asked.data]);
  const data = asked.data ?? (asked.status === "refused" ? undefined : last.current);

  const [gone, setGone] = useState<ReadonlySet<string>>(new Set());
  // La liste relue ne les a plus : il n'y a plus rien à cacher.
  useEffect(() => {
    if (!asked.data) return;
    const here = new Set(asked.data.tiles.map((tile) => tile.target));
    setGone((was) => (was.size > 0 && ![...was].some((target) => here.has(target)) ? new Set() : was));
  }, [asked.data]);
  const tiles = useMemo(() => {
    const all = data?.tiles ?? NONE;
    return gone.size === 0 ? all : all.filter((tile) => !gone.has(tile.target));
  }, [data, gone]);

  const write = useCallback(async (some: readonly TitleTile[], on: boolean) => {
    const hide = (targets: readonly string[], away: boolean) => setGone((was) => {
      const next = new Set(was);
      targets.forEach((target) => (away ? next.add(target) : next.delete(target)));
      return next;
    });
    hide(some.map((tile) => tile.target), !on);
    const refused = await askOrRefuse({ domain: "library", type: "wallSetListed", list, tiles: [...some], on }).catch(() => some.map((tile) => tile.key));
    if (refused.length > 0) hide(some.filter((tile) => refused.includes(tile.key)).map((tile) => tile.target), on);
    return refused.length === 0;
  }, [list]);
  const remove = useCallback((some: readonly TitleTile[]) => write(some, false), [write]);
  const restore = useCallback((some: readonly TitleTile[]) => write(some, true), [write]);

  const sorts = data?.sorts;
  const sorted = useMemo<Browse>(() => (sorts ? { ...browse, sorts } : browse), [browse, sorts]);
  return {
    list, data, tiles, browse: sorted, kind, setKind, stage, setStage, group, setGroup, presence, setPresence, remove, restore,
    status: data ? "ready" : asked.status, reload: asked.reload,
  };
}
