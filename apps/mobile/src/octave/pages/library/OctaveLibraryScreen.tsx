/**
 * Octave mobile — la BIBLIOTHÈQUE : les titres likés en tête, puis ses trois rayons d'un appui (dans l'adresse, `?tab=`), chacun avec
 * ce qu'on y fait. Le tri des albums est retenu sur l'appareil.
 */
import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useLocalSearchParams, useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import {
  LIBRARY_ALBUM_SORT_KEY, MOBILE_LIBRARY_DEFAULT_TAB, MOBILE_LIBRARY_TABS, mobileLibraryTabParam, parseAlbumSort, parseLibraryTab, type LibraryAlbumSort, type LibraryTab,
} from "@tentacle-tv/shared/octave";
import { GiantTitle, Segmented } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { ImportedShelf } from "../../releases";
import { useDeviceStore } from "../env/pagesEnv";
import { LibraryView } from "./LibraryView";
import { AlbumTools, PlaylistTools } from "./LibraryTools";
import { LikedBanner } from "./LikedBanner";
import { useLibraryList } from "./useLibraryList";

export function OctaveLibraryScreen() {
  const { t } = useTranslation("music");
  const router = useRouter();
  const store = useDeviceStore();
  const offline = useOfflineMode();
  const params = useLocalSearchParams<{ tab?: string }>();
  const tab = parseLibraryTab(Array.isArray(params.tab) ? params.tab[0] : params.tab, MOBILE_LIBRARY_DEFAULT_TAB);
  const setTab = useCallback((next: LibraryTab) => router.setParams({ tab: mobileLibraryTabParam(next) }), [router]);
  const [sort, setSort] = useState<LibraryAlbumSort>(() => parseAlbumSort(store.getItem(LIBRARY_ALBUM_SORT_KEY)));
  const keepSort = useCallback((next: LibraryAlbumSort) => {
    setSort(next);
    store.setItem(LIBRARY_ALBUM_SORT_KEY, next);
  }, [store]);
  const list = useLibraryList(tab, sort);
  const head = (
    <View style={st.head}>
      <GiantTitle size="page" max={46} lines={1}>{t("library.title")}</GiantTitle>
      <LikedBanner />
      <Segmented options={MOBILE_LIBRARY_TABS.map((key) => ({ key, label: t(`library.${key}`) }))} value={tab} onChange={setTab} label={t("library.title")} style={st.tabs} />
      {tab === "playlists" && !offline ? <PlaylistTools none={list.none} /> : null}
      {tab === "albums" ? <AlbumTools sort={sort} onSort={keepSort} offline={offline} /> : null}
      {tab === "albums" && !offline ? <ImportedShelf /> : null}
    </View>
  );
  return <LibraryView tab={tab} title={t("library.title")} list={list} root head={head} />;
}

const st = StyleSheet.create({
  head: { gap: 14, marginBottom: 14 },
  tabs: { maxWidth: 720 },
});
