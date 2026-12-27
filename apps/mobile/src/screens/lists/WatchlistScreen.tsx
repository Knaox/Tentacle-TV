/**
 * MA LISTE : ses titres en lignes, chacun où l'on en est, « Lancer la soirée », et les étapes en puces. Glisser une ligne la
 * lit ou la retire ; « Annuler » la rend. En grille, et à plusieurs, depuis « Trier et filtrer ».
 */
import { useCallback, useMemo, useState } from "react";
import { RefreshControl, StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useTentacleConfig } from "@tentacle-tv/api-client";
import { PageBack } from "@/components/catalog/PageBack";
import { PosterWall } from "@/components/catalog/PosterWall";
import { useTileImages } from "@/components/catalog/tile";
import { WallScroll } from "@/components/catalog/WallScroll";
import { PageTrouble } from "@/components/catalog/WallStates";
import { DOCK_ROOM, SelectionDock, UndoDock } from "@/components/collection/FloatingDock";
import { ListFilters } from "@/components/collection/ListFilters";
import { ListHead } from "@/components/collection/ListHead";
import { useListGestures } from "@/components/collection/useListGestures";
import { useListPage, type ListStage } from "@/components/collection/useListPage";
import { ActiveFilters } from "@/components/filters/ActiveFilters";
import { FilterSheet } from "@/components/filters/FilterSheet";
import { useFilterChips } from "@/components/filters/useFilterWords";
import { ResumeRail } from "@/components/watchlist/ResumeRail";
import { TitleLines } from "@/components/watchlist/TitleLines";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { Bone, Button, Chips, Gutter, Message, SkinProvider, Txt, useGrid, useGutters, useKitSize, useLook, useSettledColor } from "@/kit";
import { useScreenScroll } from "@/kit/navigation";
import { useGoToRoot, useShellInsets } from "@/kit/shell";
import { useCounts } from "@/hooks/useCounts";

const STAGES: readonly { key: ListStage; label: string; empty: string }[] = [
  { key: "all", label: "stageAll", empty: "emptyBody" },
  { key: "new", label: "stageNew", empty: "stageEmptyNew" },
  { key: "inProgress", label: "stageInProgress", empty: "stageEmptyInProgress" },
  { key: "watched", label: "stageWatched", empty: "stageEmptyWatched" },
];
/** La vue choisie sur cet appareil ; la même clé que le web et le bureau : elle ne se renomme pas. */
const VIEW_KEY = "tentacle_watchlist_view";

export function WatchlistScreen() {
  const { t } = useTranslation(["common", "watchlist", "mue", "library"]);
  const { counted } = useCounts();
  const { pad } = useKitSize();
  const { left, right } = useGutters();
  const insets = useShellInsets();
  const router = useRouter();
  const goToRoot = useGoToRoot();
  const grid = useGrid();
  const images = useTileImages(grid.cell, 110);
  const page = useListPage("watchlist", images);
  const { data, tiles, browse, stage, setStage, kind, presence } = page;
  const { selection, open, hold, removeOne, removeChosen, question, busy, undo, forgetUndo, evening, starting } = useListGestures(page);
  const [filtering, setFiltering] = useState(false);
  const [asGrid, setAsGrid] = useGridView();
  const scroll = useScreenScroll();
  const name = t("common:myList");

  const genres = useMemo(() => (data?.genres ?? []).map((one) => ({ id: one.Id, name: one.Name })), [data]);
  const platforms = useMemo(() => data?.platforms ?? [], [data]);
  const chips = useFilterChips(browse.state, genres, platforms);
  const narrowed = chips.length > 0 || kind !== "all" || presence !== "all" || (browse.state?.search ?? "") !== "";
  const stages = useMemo(() => STAGES.filter((one) => one.key === "all" || one.key === stage || (data?.stages[one.key] ?? 0) > 0)
    .map((one) => ({ key: one.key, label: t(`watchlist:${one.label}` as "watchlist:stageAll") })), [data, stage, t]);
  const facts = data && data.total > 0 ? [
    t("watchlist:statTotal", counted(data.total)), data.time,
    data.summary.inProgress > 0 ? t("watchlist:statInProgress", counted(data.summary.inProgress)) : null,
    data.presence.onDemandTotal > 0 ? t("mue:library.onDemandCount", counted(data.presence.onDemandTotal)) : null,
  ].filter(Boolean).join(", ") : "";
  const clear = useCallback(() => {
    chips.forEach((chip) => browse.apply(chip.remove));
    browse.apply({ kind: "setSearch", value: "" });
    page.setKind("all");
    page.setPresence("all");
    setStage("all");
  }, [chips, browse, page, setStage]);

  // La page porte les couleurs de son premier titre.
  const dress = data?.tiles[0];
  const face = useLook({ id: dress?.id ?? "", pictures: dress?.poster ? [dress.poster] : [] });
  const pull = usePullToRefresh(page.reload);
  const { keys } = selection;
  const empty = data !== undefined && data.total === 0;

  return (
    <SkinProvider face={face}>
      <View style={StyleSheet.absoluteFill}>
        <WallScroll scroll={scroll} foot={keys ? DOCK_ROOM : 0} refreshControl={<Refresh pull={pull} top={insets.top} />}>
          <Gutter>
            <ListHead
              list="watchlist" name={name} facts={facts} bare={!data || empty} onFilters={() => setFiltering(true)}
              lead={<Button kind="action" icon="play-fill" wide={!pad} busy={starting} disabled={tiles.length === 0} onPress={evening}>{t("mue:library.evening")}</Button>}
            />
            {page.status === "loading" ? <Waiting pad={pad} /> : null}
            {page.status === "refused" ? <View style={st.state}><PageTrouble onRetry={() => void page.reload()} /></View> : null}
            {empty ? (
              <Message art="mascot" title={t("common:emptyWatchlist")} text={t("watchlist:emptyBody")} style={st.state}>
                <Button kind="action" wide icon="house-fill" onPress={() => goToRoot("/")}>{t("watchlist:emptyExplore")}</Button>
                <Button wide icon="magnifying_glass-regular" onPress={() => router.push("/search")}>{t("watchlist:emptySearch")}</Button>
              </Message>
            ) : null}
            {data && !empty ? (
              <>
                {data.resume.length > 0 && stage === "all" && !narrowed && !keys ? <ResumeRail titles={data.resume} onHold={hold} /> : null}
                {stages.length > 1 ? <View style={st.stages}><Chips options={stages} value={stage} onChange={setStage} label={t("watchlist:stageFilterLabel")} /></View> : null}
                <ActiveFilters chips={chips} apply={browse.apply} />
                {tiles.length === 0 ? (
                  <Message
                    art={{ icon: "bookmark_simple-regular" }} style={st.state} title={t("library:emptyFilteredTitle")}
                    text={t(stage === "all" ? "library:emptyFilteredHint" : `watchlist:${STAGES.find((one) => one.key === stage)!.empty}` as "watchlist:emptyBody")}
                  >
                    <Button onPress={clear}>{t("watchlist:showAll")}</Button>
                  </Message>
                ) : null}
              </>
            ) : null}
          </Gutter>
          {data && tiles.length > 0 ? (asGrid ? (
            <PosterWall tiles={tiles} grid={grid} scrollY={scroll.scrollY} selected={keys} onOpen={open} onHold={hold} style={{ marginLeft: left, marginRight: right }} />
          ) : <TitleLines tiles={tiles} data={data} scrollY={scroll.scrollY} selected={keys} onOpen={open} onHold={hold} onRemove={removeOne} />) : null}
          {data && tiles.length > 0 && !asGrid && !keys ? <Gutter style={st.hint}><Txt kind="note" tone="ink3" center>{t("library:swipeHint")}</Txt></Gutter> : null}
        </WallScroll>
        <PageBack title={name} face={face} />
        <FilterSheet
          visible={filtering} onClose={() => setFiltering(false)} browse={browse} genres={genres} platforms={platforms} favorites count={data ? tiles.length : null}
          extra={<ListFilters page={page} name={name} grid={{ on: asGrid, set: setAsGrid }} onSelect={() => { setFiltering(false); selection.start(); }} />}
        />
        {keys ? (
          <SelectionDock count={keys.size} total={tiles.length} question={question} busy={busy} onAll={() => selection.all(tiles.map((tile) => tile.key))} onRemove={removeChosen} onStop={selection.stop} />
        ) : undo ? <UndoDock text={undo.text} onUndo={undo.run} onGone={forgetUndo} /> : null}
      </View>
    </SkinProvider>
  );
}

/** L'anneau du geste, à l'encre de la page. */
export function Refresh({ pull, top, ...rest }: { pull: ReturnType<typeof usePullToRefresh>; top: number }) {
  const tint = useSettledColor("ink3");
  return <RefreshControl {...rest} refreshing={pull.refreshing} onRefresh={pull.onRefresh} tintColor={tint} progressViewOffset={top} />;
}

function Waiting({ pad }: { pad: boolean }) {
  const wide = pad ? 66 : 58;
  return (
    <View style={st.waiting}>
      <Bone height={50} radius={25} />
      {[0, 1, 2, 3, 4].map((i) => (
        <View key={i} style={st.line}>
          <Bone width={wide} height={wide * 1.5} radius={9} rank={i} />
          <View style={st.words}><Bone width="64%" height={24} radius={8} rank={i} /><Bone width="42%" height={14} radius={7} rank={i} /></View>
        </View>
      ))}
    </View>
  );
}

function useGridView(): [boolean, (on: boolean) => void] {
  const { storage } = useTentacleConfig();
  const [on, setOn] = useState(() => storage.getItem(VIEW_KEY) === "grid");
  const set = useCallback((next: boolean) => {
    setOn(next);
    storage.setItem(VIEW_KEY, next ? "grid" : "list");
  }, [storage]);
  return [on, set];
}

const st = StyleSheet.create({
  state: { marginTop: 34 },
  stages: { marginTop: 18, marginBottom: 12 },
  hint: { marginTop: 18 },
  waiting: { marginTop: 20, gap: 18 },
  line: { flexDirection: "row", alignItems: "center", gap: 15 },
  words: { flex: 1, gap: 10 },
});
