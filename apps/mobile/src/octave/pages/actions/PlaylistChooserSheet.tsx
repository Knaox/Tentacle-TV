/**
 * Octave mobile — « AJOUTER À UNE PLAYLIST » : un titre, ou plusieurs d'un seul geste. Les favorites d'abord, dans l'ordre personnel,
 * puis les autres ; en créer une, c'est écrire son nom. La demande vient du magasin commun (la feuille d'un titre, « Changer » d'un
 * avis, une sélection) ; les gestes sont ceux du bureau. Seules les playlists modifiables se proposent.
 */
import { memo, useState, useSyncExternalStore } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { chooserSnapshot, closePlaylistChooser, subscribeChooser, usePlaylistChooserSections, type ChooserRequest } from "@tentacle-tv/api-client";
import type { MusicPlaylist } from "@tentacle-tv/shared/music";
import { Caption, Field, Icon, Press, RoundButton, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { useMobileBulkGestures, useMobileTrackActions } from "../env/useMobileActionsUi";
import { usePlaylistCount } from "../ui/Cards";
import { LibraryPlaylistArtwork } from "../ui/PlaylistArtwork";
import { SheetHead } from "../ui/SheetHead";
import { useLastValue } from "../ui/useLastValue";
import { TrackRowsSkeleton } from "../ui/ViewStates";

const PlaylistLine = memo(function PlaylistLine({ playlist, disabled, onPick }: { playlist: MusicPlaylist; disabled: boolean; onPick: (playlist: MusicPlaylist) => void }) {
  const count = usePlaylistCount(playlist);
  return (
    <Press label={`${playlist.name}, ${count}`} disabled={disabled} scale={0.985} onPress={() => onPick(playlist)} style={st.row}>
      <LibraryPlaylistArtwork playlist={playlist} size={50} radius={11} />
      <View style={st.words}>
        <Txt kind="row" lines={1}>{playlist.name}</Txt>
        <Txt kind="cardNote" tone="ink3">{count}</Txt>
      </View>
      <Icon name="plus-bold" size={15} tone="ink3" />
    </Press>
  );
});

function Chooser({ request, title }: { request: ChooserRequest; title: string }) {
  const { t } = useTranslation("music");
  const { t: tf } = useTranslation("musicFavorites");
  const { tracks, moveFrom } = request;
  const sections = usePlaylistChooserSections(moveFrom?.jellyfinId);
  const actions = useMobileTrackActions();
  // Plusieurs titres (sélection, tout un album) : UN geste groupé, ordre gardé, doublons au choix, une seule playlist créée.
  const bulk = useMobileBulkGestures();
  const many = tracks.length > 1 && !moveFrom;
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const wanted = name.trim();

  const run = async (add: () => Promise<boolean>) => {
    if (busy) return;
    setBusy(true);
    const added = await add().finally(() => setBusy(false));
    if (added) closePlaylistChooser();
  };
  const each = async (add: (track: ChooserRequest["tracks"][number]) => Promise<boolean>) => {
    let added = false;
    for (const track of tracks) added = (await add(track)) || added;
    // « Changer » d'un avis : le titre quitte celle où il venait d'entrer.
    if (added && moveFrom && tracks[0]) await actions.removeFromPlaylist(tracks[0], moveFrom);
    return added;
  };
  const pick = (playlist: MusicPlaylist) => void run(() => (many ? bulk.addToPlaylist(tracks, playlist) : each((track) => actions.addToPlaylist(track, playlist))));
  const create = () => { if (wanted) void run(() => (many ? bulk.createPlaylistAndAdd(tracks, wanted) : each((track) => actions.createPlaylistAndAdd(track, wanted)))); };
  const lines = (playlists: readonly MusicPlaylist[]) => playlists.map((playlist) => <PlaylistLine key={playlist.jellyfinId} playlist={playlist} disabled={busy} onPick={pick} />);
  const split = sections.favorites.length > 0;
  return (
    <SheetScroll>
      <SheetHead title={title} />
      <Field
        label={t("playlist.create")} value={name} onChange={setName} onSubmitEditing={create} maxLength={200} returnKeyType="done" placeholder={t("playlist.newPlaceholder")}
        after={<RoundButton kind="action" size={40} icon="plus-bold" label={t("playlist.create")} disabled={!wanted} busy={busy} onPress={create} style={st.create} />}
      />
      <View style={st.lists}>
        {sections.pending ? <TrackRowsSkeleton count={5} /> : sections.empty ? <Txt kind="note" tone="ink3">{t("playlist.none")}</Txt> : (
          <>
            {split ? <Caption>{tf("chooser.favorites")}</Caption> : null}
            {lines(sections.favorites)}
            {split && sections.others.length > 0 ? <Caption>{tf("chooser.others")}</Caption> : null}
            {lines(sections.others)}
          </>
        )}
      </View>
    </SheetScroll>
  );
}

export function PlaylistChooserSheet() {
  const { t } = useTranslation("music");
  const request = useSyncExternalStore(subscribeChooser, chooserSnapshot, chooserSnapshot);
  const shown = useLastValue(request);
  const count = shown?.tracks.length ?? 0;
  const title = count > 1 ? t("selection.chooseTitle", { count }) : t(shown?.moveFrom ? "playlist.moveTitle" : "playlist.chooseTitle", { title: shown?.tracks[0]?.title ?? "" });
  return <Sheet visible={request !== null} onClose={closePlaylistChooser} label={title}>{shown ? <Chooser request={shown} title={title} /> : null}</Sheet>;
}

const st = StyleSheet.create({
  row: { minHeight: 64, flexDirection: "row", alignItems: "center", gap: 14 },
  words: { flex: 1, minWidth: 0, gap: 2 },
  create: { marginRight: 7 },
  lists: { marginTop: 14 },
});
