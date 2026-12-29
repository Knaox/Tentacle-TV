/** Octave mobile — où en est l'import d'une sortie : chaque fichier, l'album dès qu'il est lu, la fin, ou ce qui l'arrête. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OctaveReleaseView } from "@tentacle-tv/core/generated/octave/OctaveReleaseView";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { Button, Progress, Txt } from "@/kit";
import { Artwork } from "../pages/ui/Artwork";
import { artOf } from "../pages/ui/rowArt";
import { SheetHead } from "../pages/ui/SheetHead";

interface Props {
  state: OctaveReleaseView;
  onHide: () => void;
  onCancel: () => void;
  onResume: () => void;
  onOpen: (album: MusicAlbum) => void;
  onAnother: () => void;
}

const albumOf = (state: OctaveReleaseView) => state.album as unknown as MusicAlbum | null;
const artistsOf = (album: MusicAlbum) => album.artists.map((artist) => artist.name).join(", ");

export function ReleaseProgressView(props: Props) {
  const { state, onAnother } = props;
  const { t } = useTranslation("musicReleases");
  if (state.phase === "done") return <Done {...props} />;
  if (state.phase !== "failed") return <Going {...props} />;
  return (
    <View style={st.stack}>
      <Txt tone="bad" accessibilityRole="alert">{t(`refusal.${state.refusal ?? "failed"}`)}</Txt>
      <Button kind="action" size="big" wide onPress={onAnother}>{t("retry")}</Button>
    </View>
  );
}

function Done({ state, onOpen, onAnother }: Props) {
  const { t } = useTranslation("musicReleases");
  const album = albumOf(state);
  return (
    <View style={st.stack}>
      {album ? <SheetHead art={<Artwork url={album.artworkUrl} art={artOf(album)} size={96} radius={16} />} title={album.title} note={`${artistsOf(album)} · ${t("doneAlbums", { count: state.albums })}`} /> : <Txt tone="ink2">{t("doneNothingNew")}</Txt>}
      {state.duplicates > 0 ? <Txt kind="note" tone="ink3">{t("doneDuplicates", { count: state.duplicates })}</Txt> : null}
      {state.refused > 0 ? <Txt kind="note" tone="warn">{t("doneRefused", { count: state.refused })}</Txt> : null}
      {album ? <Button kind="action" size="big" wide onPress={() => onOpen(album)}>{t("openAlbum")}</Button> : null}
      <Button wide onPress={onAnother}>{t("another")}</Button>
    </View>
  );
}

function Going({ state, onHide, onCancel, onResume }: Props) {
  const { t } = useTranslation("musicReleases");
  const { sending, bytes, files } = state;
  const paused = state.phase === "paused";
  // L'album paraît dès que le serveur l'a lu (premier fichier d'un lot), avec sa pochette.
  const early = albumOf(state);
  const line = paused ? t("pausedHint")
    : state.source === "bandcamp" ? t("linkReading")
    : sending ? t("sendingFile", { name: sending.name, index: sending.index, total: sending.total })
    : bytes ? t("bytes", { sent: bytes.sent, total: bytes.total }) : "";
  return (
    <View style={st.stack}>
      <View>
        <Txt kind="strong" tone={paused ? "warn" : "ink"}>{t(`phase.${state.phase}`)}</Txt>
        {line ? <Txt kind="note" tone="ink3" lines={2} accessibilityLiveRegion="polite">{line}</Txt> : null}
      </View>
      {early ? <SheetHead art={<Artwork url={early.artworkUrl} art={artOf(early)} size={56} radius={12} />} title={early.title} note={artistsOf(early)} /> : null}
      <Progress value={state.fraction} height={6} label={t(`phase.${state.phase}`)} />
      {files.map((file, i) => (
        <View key={file.id} style={st.file}>
          <Txt kind="note" tone={i + 1 === sending?.index ? "ink" : "ink2"} lines={1} style={st.name}>{file.name}</Txt>
          <Txt kind="note" tone={file.state === "refused" ? "warn" : "ink3"}>{file.state === "refused" && file.refusal ? t(`refusal.${file.refusal}`) : t(`file.${file.state}`)}</Txt>
        </View>
      ))}
      {paused ? <Button kind="action" size="big" wide onPress={onResume}>{t("resume")}</Button> : <Button wide onPress={onHide}>{t("hide")}</Button>}
      <Button kind="quiet" wide onPress={onCancel}>{t("cancel")}</Button>
    </View>
  );
}

const st = StyleSheet.create({
  stack: { gap: 14 },
  file: { flexDirection: "row", alignItems: "center", gap: 12 },
  name: { flex: 1, minWidth: 0 },
});
