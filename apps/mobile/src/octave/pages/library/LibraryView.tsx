/**
 * Octave mobile — un rayon de la bibliothèque (playlists, albums, artistes) : « Vos favoris » en tête, puis le reste, dans l'ordre
 * personnel. Les albums en grille ; au téléphone, les playlists et les artistes en lignes. Il ne monte que ce qui se voit et charge
 * la suite avant qu'on l'atteigne. « Réordonner », au titre d'une section ou dans la feuille d'un élément, y pose des poignées.
 */
import { useCallback, useEffect, useMemo, useState, type ReactElement } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { LibraryTab } from "@tentacle-tv/shared/octave";
import { Button, Spinner, TextLink, Title, useContentWidth, useKitSize } from "@/kit";
import { layoutGrid } from "@/kit/components/measures";
import { PageHead } from "@/kit/shell";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { ShelfReorderList } from "../../collections/reorder/ShelfReorderList";
import { useOctavePageScroll, type OctavePageScroll } from "../../layout/useOctavePageScroll";
import { OfflineMissingState } from "../../offline/OfflinePageFallback";
import { openPlaylistSheet } from "../../playlists/sheets/playlistSheetStore";
import { MusicHead } from "../ui/MusicHead";
import { MusicList, MusicPage } from "../ui/MusicPage";
import { ShelfSkeleton } from "../ui/Shelf";
import { EmptyState, ErrorState, TrackRowsSkeleton } from "../ui/ViewStates";
import { LibraryCard, LibraryLine, useReorderItemOf } from "./LibraryCard";
import { buildLibraryRows, type LibraryRow, type LibrarySectionId } from "./libraryRows";
import type { LibraryItem } from "./useLibraryShelfView";
import type { LibraryShelfList } from "./useLibraryList";

interface LibraryViewProps {
  tab: LibraryTab;
  title: string;
  list: LibraryShelfList;
  /** Une racine (la barre et le commutateur) ; sinon, une page avec son retour. */
  root: boolean;
  /** Sous le grand titre. */
  head: ReactElement;
  /** Demandé d'ailleurs (« Réordonner » de l'accueil) : le rayon s'ouvre sur le tri de cette section. */
  reorder?: LibrarySectionId | null;
}

export function LibraryView({ tab, title, list, root, head, reorder = null }: LibraryViewProps) {
  const { t } = useTranslation("music");
  const { t: tl } = useTranslation("musicLists");
  const { t: tf } = useTranslation("musicFavorites");
  const { pad } = useKitSize();
  const width = useContentWidth();
  const offline = useOfflineMode();
  const page = useOctavePageScroll();
  const { favorites, rest, keyOf, shelf } = list.view;
  const lines = !pad && tab !== "albums";
  const grid = layoutGrid(width, pad, { columns: lines ? 1 : 2, min: tab === "artists" ? 132 : 164, gap: pad ? 18 : 14, rowGap: pad ? 24 : 20 });
  const rows = useMemo(() => buildLibraryRows({ favorites, rest, columns: grid.columns, keyOf }), [favorites, rest, grid.columns, keyOf]);
  const [reordering, setReordering] = useState<LibrarySectionId | null>(null);
  useEffect(() => setReordering(reorder), [tab, reorder]);

  // Hors ligne, l'ordre des playlists s'applique aussitôt et part au retour du réseau ; les autres rayons ne sont pas entiers.
  const canReorder = useCallback((section: LibrarySectionId) => {
    const shown = section === "favorites" ? favorites : rest;
    return (tab === "playlists" || !offline) && shown.length > 1 && shelf.ordered(keyOf(shown[0]!));
  }, [favorites, keyOf, offline, rest, shelf, tab]);
  const menus = useMemo(() => {
    const menu = (section: LibrarySectionId) => ({ shelf, onReorder: canReorder(section) ? () => setReordering(section) : undefined });
    return { favorites: menu("favorites"), rest: menu("rest") };
  }, [canReorder, shelf]);
  const nameOf = (section: LibrarySectionId) => (section === "favorites" ? tf("shelfTitle") : tf(`restTitle.${tab}`));
  const itemOf = useReorderItemOf();

  if (reordering) {
    const shown = reordering === "favorites" ? favorites : rest;
    return <Reordering page={page} root={root} title={nameOf(reordering)} items={shown.map((item) => itemOf(item, keyOf(item)))} onMove={shelf.move} onDone={() => setReordering(null)} />;
  }
  const renderRow = ({ item: row }: { item: LibraryRow<LibraryItem> }) => {
    if (row.type === "title") {
      return (
        <View style={st.title}>
          <Title size="section" lines={1} style={st.grow}>{nameOf(row.section)}</Title>
          {canReorder(row.section) ? <TextLink label={`${tf("actions.reorder")} : ${nameOf(row.section)}`} onPress={() => setReordering(row.section)}>{tf("actions.reorder")}</TextLink> : null}
        </View>
      );
    }
    if (lines) return <LibraryLine item={row.items[0]!} menu={menus[row.section]} />;
    return (
      <View style={{ flexDirection: "row", gap: grid.gap, paddingBottom: grid.rowGap }}>
        {row.items.map((item) => <LibraryCard key={keyOf(item)} item={item} width={grid.cell} menu={menus[row.section]} />)}
      </View>
    );
  };
  const none = favorites.length + rest.length === 0;
  const empty = none && offline ? <OfflineMissingState />
    : list.pending ? (lines ? <TrackRowsSkeleton count={7} /> : <ShelfSkeleton />)
    : list.failed ? <ErrorState onRetry={list.reload} />
    : tab === "playlists" ? <EmptyState icon="playlist-regular" title={t("views.playlistsEmptyTitle")} hint={t("views.playlistsEmptyHint")} action={<Button kind="action" icon="plus-bold" onPress={() => openPlaylistSheet({ kind: "create" })}>{tl("newTitle")}</Button>} />
    : <EmptyState icon="books-regular" title={t("views.libraryEmptyTitle")} hint={t("views.libraryEmptyHint")} />;
  return (
    <MusicPage>
      <MusicList
        page={page} root={root} key={`${tab}:${grid.columns}`} data={rows} keyExtractor={(row) => row.key} renderItem={renderRow} onEndReached={list.more} onEndReachedThreshold={1.2}
        ListHeaderComponent={head} ListEmptyComponent={empty} ListFooterComponent={list.loadingMore ? <View style={st.more}><Spinner tone="ink3" /></View> : null}
        initialNumToRender={8} maxToRenderPerBatch={6} windowSize={7}
      />
      {root ? <MusicHead page={page} title={title} /> : <PageHead title={title} scrollY={page.scrollY} />}
    </MusicPage>
  );
}

interface ReorderingProps extends Pick<Parameters<typeof ShelfReorderList>[0], "items" | "title" | "onMove"> { page: OctavePageScroll; root: boolean; onDone: () => void }

function Reordering({ page, root, onDone, ...list }: ReorderingProps) {
  const { t } = useTranslation("musicFavorites");
  return (
    <MusicPage>
      <ShelfReorderList {...list} scroll={page} />
      <PageHead title={list.title} scrollY={page.scrollY} onBack={root ? null : undefined} actions={[{ key: "done", icon: "check-bold", label: t("reorder.done"), onPress: onDone }]} />
    </MusicPage>
  );
}

const st = StyleSheet.create({
  title: { flexDirection: "row", alignItems: "center", gap: 12, paddingTop: 20, paddingBottom: 12 },
  grow: { flex: 1 },
  more: { alignItems: "center", paddingVertical: 20 },
});
