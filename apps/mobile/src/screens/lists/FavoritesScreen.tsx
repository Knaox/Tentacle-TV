/**
 * MES FAVORIS : le bilan en deux tuiles, les titres sur le mur, ensemble ou rangés par type, visionnage, genre ou décennie,
 * en groupes qu'on replie. À plusieurs, depuis « Trier et filtrer ».
 */
import { Fragment, useCallback, useMemo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { FavoritesGroupMode } from "@tentacle-tv/core/generated/FavoritesGroupMode";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { PageBack } from "@/components/catalog/PageBack";
import { PosterWall } from "@/components/catalog/PosterWall";
import { useTileImages } from "@/components/catalog/tile";
import { WallScroll } from "@/components/catalog/WallScroll";
import { PageTrouble, WallWaiting } from "@/components/catalog/WallStates";
import { DOCK_ROOM, SelectionDock, UndoDock } from "@/components/collection/FloatingDock";
import { ListFilters } from "@/components/collection/ListFilters";
import { ListHead } from "@/components/collection/ListHead";
import { useListGestures } from "@/components/collection/useListGestures";
import { useListPage } from "@/components/collection/useListPage";
import { FavoriteTiles } from "@/components/favorites/FavoriteTiles";
import { GroupHead } from "@/components/favorites/FavoriteGroup";
import { ActiveFilters } from "@/components/filters/ActiveFilters";
import { FilterSheet } from "@/components/filters/FilterSheet";
import { useFilterChips } from "@/components/filters/useFilterWords";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { Button, Chips, Gutter, Message, SkinProvider, useGrid, useGutters, useLook } from "@/kit";
import { useScreenScroll } from "@/kit/navigation";
import { useGoToRoot, useShellInsets } from "@/kit/shell";
import { Refresh } from "./WatchlistScreen";
import { useCounts } from "@/hooks/useCounts";

const GROUPS: readonly { key: FavoritesGroupMode; label: string }[] = [
  { key: "none", label: "library:together" }, { key: "type", label: "library:byType" }, { key: "status", label: "library:byStatus" },
  { key: "genre", label: "library:byGenre" }, { key: "decade", label: "library:byDecade" },
];
const NOTHING: ReadonlySet<string> = new Set();

export function FavoritesScreen() {
  const { t } = useTranslation(["common", "favorites", "library", "mue"]);
  const { counted } = useCounts();
  const { left, right } = useGutters();
  const insets = useShellInsets();
  const goToRoot = useGoToRoot();
  const grid = useGrid();
  const page = useListPage("favorites", useTileImages(grid.cell, 250));
  const { data, tiles, browse, group, setGroup } = page;
  const { selection, open, hold, removeChosen, question, busy, undo, forgetUndo } = useListGestures(page);
  const [filtering, setFiltering] = useState(false);
  const [folded, setFolded] = useState(NOTHING);
  const scroll = useScreenScroll();
  const name = t("common:myFavorites");
  const { keys } = selection;

  const genres = useMemo(() => (data?.genres ?? []).map((one) => ({ id: one.Id, name: one.Name })), [data]);
  const platforms = useMemo(() => data?.platforms ?? [], [data]);
  const chips = useFilterChips(browse.state, genres, platforms);
  const groups = useMemo(() => GROUPS.map((one) => ({ key: one.key, label: t(one.label as "library:together") })), [t]);
  const pickGroup = useCallback((next: FavoritesGroupMode) => { setFolded(NOTHING); setGroup(next); }, [setGroup]);
  const fold = useCallback((key: string) => setFolded((was) => {
    const next = new Set(was);
    if (!next.delete(key)) next.add(key);
    return next;
  }), []);
  const clear = useCallback(() => {
    chips.forEach((chip) => browse.apply(chip.remove));
    browse.apply({ kind: "setSearch", value: "" });
    page.setKind("all");
    page.setPresence("all");
  }, [chips, browse, page]);

  // Chaque groupe retrouve ses tuiles par leurs clés : un titre retiré n'y est plus.
  const sections = useMemo(() => {
    if (!data || data.groups.length === 0) return [{ key: "", label: null, tiles }];
    const known = new Map(tiles.map((tile) => [tile.key, tile]));
    return data.groups.map((one) => ({
      key: one.key, label: one.label, tiles: one.keys.map((key) => known.get(key)).filter((tile): tile is TitleTile => tile !== undefined),
    })).filter((one) => one.tiles.length > 0);
  }, [data, tiles]);

  const facts = data && data.total > 0 ? [
    t("library:hearts", counted(data.total)), data.time ? t("mue:library.ofFilms", { time: data.time }) : null,
    data.presence.onDemandTotal > 0 ? t("mue:library.onDemandCount", counted(data.presence.onDemandTotal)) : null,
  ].filter(Boolean).join(", ") : "";
  const dress = data?.tiles[0];
  const face = useLook({ id: dress?.id ?? "", pictures: dress?.poster ? [dress.poster] : [] });
  const pull = usePullToRefresh(page.reload);
  const empty = data !== undefined && data.total === 0;
  const status = browse.state?.statusFilter || null;
  const begun = tiles.find((tile) => tile.progress);
  const unseen = tiles.find((tile) => !tile.watched && !tile.progress);

  return (
    <SkinProvider face={face}>
      <View style={StyleSheet.absoluteFill}>
        <WallScroll scroll={scroll} foot={keys ? DOCK_ROOM : 0} refreshControl={<Refresh pull={pull} top={insets.top} />}>
          <Gutter>
            <ListHead list="favorites" name={name} facts={facts} bare={!data || empty} onFilters={() => setFiltering(true)} />
            {page.status === "loading" ? <View style={st.state}><WallWaiting grid={grid} /></View> : null}
            {page.status === "refused" ? <View style={st.state}><PageTrouble onRetry={() => void page.reload()} /></View> : null}
            {empty ? (
              <Message art="mascot" title={t("favorites:emptyTitle")} text={t("favorites:emptyBody")} style={st.state}>
                <Button kind="action" wide icon="film_strip-fill" onPress={() => goToRoot("/libraries")}>{t("favorites:emptyBrowse")}</Button>
                <Button wide icon="sparkle-regular" onPress={() => goToRoot("/for-you")}>{t("favorites:emptyForYou")}</Button>
              </Message>
            ) : null}
            {data && !empty ? (
              <>
                {keys ? null : (
                  <View style={st.tiles}>
                    <FavoriteTiles
                      resume={{ count: data.counts.resume, tile: begun }} unseen={{ count: data.counts.notPlayed, tile: unseen }} status={status}
                      onStatus={(value) => browse.apply({ kind: "setStatusFilter", value })}
                    />
                  </View>
                )}
                <View style={st.groups}><Chips options={groups} value={group} onChange={pickGroup} label={t("favorites:groupBy")} /></View>
                <ActiveFilters chips={chips} apply={browse.apply} />
                {tiles.length === 0 ? (
                  <Message art={{ icon: "heart-regular" }} title={t("library:emptyFilteredTitle")} text={t("library:emptyFilteredHint")} style={st.state}>
                    <Button onPress={clear}>{t("favorites:showAll")}</Button>
                  </Message>
                ) : null}
              </>
            ) : null}
          </Gutter>
          {tiles.length > 0 ? sections.map((one) => (
            <Fragment key={one.key}>
              {one.label ? <Gutter><GroupHead label={one.label} count={one.tiles.length} folded={folded.has(one.key)} onToggle={() => fold(one.key)} /></Gutter> : null}
              {folded.has(one.key) ? null : (
                <PosterWall tiles={one.tiles} grid={grid} scrollY={scroll.scrollY} selected={keys} onOpen={open} onHold={hold} style={{ marginLeft: left, marginRight: right }} />
              )}
            </Fragment>
          )) : null}
        </WallScroll>
        <PageBack title={name} face={face} />
        <FilterSheet
          visible={filtering} onClose={() => setFiltering(false)} browse={browse} genres={genres} platforms={platforms} status
          count={data ? tiles.length : null}
          extra={<ListFilters page={page} name={name} onSelect={() => { setFiltering(false); selection.start(); }} />}
        />
        {keys ? (
          <SelectionDock count={keys.size} total={tiles.length} question={question} busy={busy} onAll={() => selection.all(tiles.map((tile) => tile.key))} onRemove={removeChosen} onStop={selection.stop} />
        ) : undo ? <UndoDock text={undo.text} onUndo={undo.run} onGone={forgetUndo} /> : null}
      </View>
    </SkinProvider>
  );
}

const st = StyleSheet.create({
  state: { marginTop: 34 },
  tiles: { marginTop: 22 },
  groups: { marginTop: 20, marginBottom: 14 },
});
