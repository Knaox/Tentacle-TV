/**
 * Octave mobile — « AJOUTER À UNE PLAYLIST » : un titre, ou plusieurs d'un seul geste. Les favorites d'abord, dans l'ordre personnel,
 * puis les autres (`octave.playlistChooser` : celles où ce compte peut ajouter) ; en créer une, c'est écrire son nom.
 */
import { memo, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { MusicPlaylist, MusicTrack } from "@tentacle-tv/shared/music";
import { Caption, Field, Icon, Press, RoundButton, Txt } from "@/kit";
import { Sheet, SheetScroll } from "@/kit/shell";
import { closePlaylistChooser, usePlaylistChooser } from "../../gestures/chooserStore";
import { useTrackGestures } from "../../gestures/useTrackGestures";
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

const NONE: readonly MusicPlaylist[] = [];

function Chooser({ tracks, title }: { tracks: readonly MusicTrack[]; title: string }) {
  const { t } = useTranslation("music");
  const { t: tf } = useTranslation("musicFavorites");
  const chooser = useCoreQuery({ domain: "octave", type: "playlistChooser" });
  const favorites = (chooser.data?.favorites as unknown as MusicPlaylist[] | undefined) ?? NONE;
  const others = (chooser.data?.others as unknown as MusicPlaylist[] | undefined) ?? NONE;
  const gestures = useTrackGestures();
  const [name, setName] = useState("");
  const [busy, setBusy] = useState(false);
  const wanted = name.trim();

  const run = async (add: () => Promise<boolean>) => {
    if (busy) return;
    setBusy(true);
    const added = await add().finally(() => setBusy(false));
    if (added) closePlaylistChooser();
  };
  const pick = (playlist: MusicPlaylist) => void run(() => gestures.addToPlaylist(tracks, playlist));
  const create = () => { if (wanted) void run(() => gestures.createPlaylistWith(tracks, wanted)); };
  const lines = (playlists: readonly MusicPlaylist[]) => playlists.map((playlist) => <PlaylistLine key={playlist.jellyfinId} playlist={playlist} disabled={busy} onPick={pick} />);
  const split = favorites.length > 0;
  return (
    <SheetScroll>
      <SheetHead title={title} />
      <Field
        label={t("playlist.create")} value={name} onChange={setName} onSubmitEditing={create} maxLength={200} returnKeyType="done" placeholder={t("playlist.newPlaceholder")}
        after={<RoundButton kind="action" size={40} icon="plus-bold" label={t("playlist.create")} disabled={!wanted} busy={busy} onPress={create} style={st.create} />}
      />
      <View style={st.lists}>
        {chooser.status === "loading" ? <TrackRowsSkeleton count={5} /> : favorites.length + others.length === 0 ? <Txt kind="note" tone="ink3">{t("playlist.none")}</Txt> : (
          <>
            {split ? <Caption>{tf("chooser.favorites")}</Caption> : null}
            {lines(favorites)}
            {split && others.length > 0 ? <Caption>{tf("chooser.others")}</Caption> : null}
            {lines(others)}
          </>
        )}
      </View>
    </SheetScroll>
  );
}

export function PlaylistChooserSheet() {
  const { t } = useTranslation("music");
  const tracks = usePlaylistChooser();
  const shown = useLastValue(tracks);
  const count = shown?.length ?? 0;
  const title = count > 1 ? t("selection.chooseTitle", { count }) : t("playlist.chooseTitle", { title: shown?.[0]?.title ?? "" });
  return <Sheet visible={tracks !== null} onClose={closePlaylistChooser} label={title}>{shown ? <Chooser tracks={shown} title={title} /> : null}</Sheet>;
}

const st = StyleSheet.create({
  row: { minHeight: 64, flexDirection: "row", alignItems: "center", gap: 14 },
  words: { flex: 1, minWidth: 0, gap: 2 },
  create: { marginRight: 7 },
  lists: { marginTop: 14 },
});
