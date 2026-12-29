/**
 * Octave mobile — la BIBLIOTHÈQUE : les titres likés en tête, puis ses trois rayons d'un appui (dans l'adresse, `?tab=`), chacun avec
 * ce qu'on y fait. Le tri des albums est retenu sur l'appareil.
 */
import { useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useLocalSearchParams, useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { GiantTitle, Segmented } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { ImportedShelf } from "../../releases";
import { octaveAlbumSort } from "../../settings/octaveSettings";
import { LibraryView } from "./LibraryView";
import { AlbumTools, PlaylistTools } from "./LibraryTools";
import { LIBRARY_TABS, libraryTabOf, libraryTabParam, type LibraryTab } from "./libraryTabs";
import { LikedBanner } from "./LikedBanner";
import { useLibraryList } from "./useLibraryList";

export function OctaveLibraryScreen() {
  const { t } = useTranslation("music");
  const router = useRouter();
  const offline = useOfflineMode();
  const params = useLocalSearchParams<{ tab?: string }>();
  const tab = libraryTabOf(params.tab);
  const setTab = useCallback((next: LibraryTab) => router.setParams({ tab: libraryTabParam(next) }), [router]);
  const sort = octaveAlbumSort.use();
  const list = useLibraryList(tab, sort, offline);
  const head = (
    <View style={st.head}>
      <GiantTitle size="page" max={46} lines={1}>{t("library.title")}</GiantTitle>
      <LikedBanner />
      <Segmented options={LIBRARY_TABS.map((key) => ({ key, label: t(`library.${key}`) }))} value={tab} onChange={setTab} label={t("library.title")} style={st.tabs} />
      {tab === "playlists" && !offline ? <PlaylistTools none={list.none} /> : null}
      {tab === "albums" ? <AlbumTools sort={sort} onSort={octaveAlbumSort.set} offline={offline} /> : null}
      {tab === "albums" && !offline ? <ImportedShelf /> : null}
    </View>
  );
  return <LibraryView tab={tab} title={t("library.title")} list={list} root head={head} />;
}

const st = StyleSheet.create({
  head: { gap: 14, marginBottom: 14 },
  tabs: { maxWidth: 720 },
});
