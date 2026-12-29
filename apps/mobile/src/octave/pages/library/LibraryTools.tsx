/** Octave mobile — ce qu'on fait d'un rayon : créer ou importer une playlist ; trier les albums, importer une sortie. */
import { memo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useMusicImport } from "@tentacle-tv/api-client";
import { Chip } from "@/kit";
import { Menu } from "@/kit/shell";
import { openPlaylistSheet } from "../../playlists/sheets/playlistSheetStore";
import { openReleaseSheet, useReleaseSources } from "../../releases";
import type { LibraryAlbumSort } from "../../settings/octaveSettings";
import { useOctavePagesProvider } from "../env/pagesEnv";

const ALBUM_SORTS: readonly { value: LibraryAlbumSort; key: string }[] = [
  { value: "recent", key: "library.sortAdded" }, { value: "name", key: "library.sortName" }, { value: "year", key: "library.sortYear" },
];

/** Créer, importer : le serveur seul le sait faire. Hors ligne, la page ne les monte pas. `none` : sans playlist, c'est la page vide qui propose d'en créer une. */
export const PlaylistTools = memo(function PlaylistTools({ none }: { none: boolean }) {
  const { t: ti } = useTranslation("musicImport");
  const { t: tl } = useTranslation("musicLists");
  const importable = useMusicImport(useOctavePagesProvider()).available;
  if (none && !importable) return null;
  return (
    <View style={st.row}>
      {none ? null : <Chip icon="plus-bold" onPress={() => openPlaylistSheet({ kind: "create" })}>{tl("newTitle")}</Chip>}
      {importable ? <Chip icon="link-regular" onPress={() => openPlaylistSheet({ kind: "import" })}>{ti("entryShort")}</Chip> : null}
    </View>
  );
});

export const AlbumTools = memo(function AlbumTools({ sort, onSort, offline }: { sort: LibraryAlbumSort; onSort: (sort: LibraryAlbumSort) => void; offline: boolean }) {
  const { t } = useTranslation("music");
  const { t: tr } = useTranslation("musicReleases");
  const anchor = useRef<View>(null);
  const [open, setOpen] = useState(false);
  const releases = useReleaseSources().length > 0 && !offline;
  const current = (ALBUM_SORTS.find((one) => one.value === sort) ?? ALBUM_SORTS[0]!).key;
  return (
    <View style={st.row}>
      <View ref={anchor} collapsable={false}><Chip icon="arrows_down_up-regular" onPress={() => setOpen(true)}>{t(current)}</Chip></View>
      {releases ? <Chip icon="upload_simple-regular" onPress={() => openReleaseSheet()}>{tr("entryShort")}</Chip> : null}
      <Menu
        anchor={anchor} visible={open} onClose={() => setOpen(false)} title={t("listOrder.sortMenu")}
        items={ALBUM_SORTS.map(({ key, value }) => ({ key: value, title: t(key), on: value === sort, onPress: () => onSort(value) }))}
      />
    </View>
  );
});

const st = StyleSheet.create({ row: { flexDirection: "row", flexWrap: "wrap", gap: 8 } });
