/**
 * Octave mobile — « Playlists », ouverte de la colonne d'une tablette ou d'un « Tout voir » : les titres likés, puis le rayon des
 * playlists de la bibliothèque, seul.
 */
import { useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useFocusEffect } from "expo-router";
import { useTranslation } from "react-i18next";
import { GiantTitle } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import type { LibrarySectionId } from "../../pages/library/libraryRows";
import { PlaylistTools } from "../../pages/library/LibraryTools";
import { LibraryView } from "../../pages/library/LibraryView";
import { LikedBanner } from "../../pages/library/LikedBanner";
import { useLibraryList } from "../../pages/library/useLibraryList";
import { takePlaylistsReorder } from "./reorderRequest";

export function OctavePlaylistsScreen() {
  const { t } = useTranslation("music");
  const offline = useOfflineMode();
  const list = useLibraryList("playlists", "recent", offline);
  // Demandé depuis l'accueil (« Vos playlists favorites » › Réordonner) : la page, déjà montée ou non, s'ouvre sur le tri.
  const [reorder, setReorder] = useState<LibrarySectionId | null>(null);
  useFocusEffect(useCallback(() => setReorder(takePlaylistsReorder()), []));
  const head = (
    <View style={st.head}>
      <GiantTitle size="page" max={46} lines={1}>{t("nav.playlists")}</GiantTitle>
      <LikedBanner />
      {offline ? null : <PlaylistTools none={list.none} />}
    </View>
  );
  return <LibraryView tab="playlists" title={t("nav.playlists")} list={list} root={false} head={head} reorder={reorder} />;
}

const st = StyleSheet.create({ head: { gap: 14, marginBottom: 14 } });
