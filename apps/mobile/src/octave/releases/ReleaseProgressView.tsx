/** Octave mobile — où en est l'import d'une sortie : chaque fichier, l'album dès qu'il est lu, la fin, ou ce qui l'arrête. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { releaseArrival, releaseFileCounts, releaseFraction, type ReleaseFlowState } from "@tentacle-tv/api-client";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { Button, Progress, Txt } from "@/kit";
import { Artwork } from "../pages/ui/Artwork";
import { SheetHead } from "../pages/ui/SheetHead";
import { sizeLabel } from "./PickedFiles";

interface Props {
  state: ReleaseFlowState;
  onHide: () => void;
  onCancel: () => void;
  onResume: () => void;
  onOpen: (album: MusicAlbum) => void;
  onAnother: () => void;
}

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

function Done({ state: { job }, onOpen, onAnother }: Props) {
  const { t } = useTranslation("musicReleases");
  const album = releaseArrival(job);
  const files = releaseFileCounts(job);
  return (
    <View style={st.stack}>
      {album ? <SheetHead art={<Artwork url={album.artworkUrl} size={96} radius={16} />} title={album.title} note={`${artistsOf(album)} · ${t("doneAlbums", { count: job?.albums.length ?? 0 })}`} /> : <Txt tone="ink2">{t("doneNothingNew")}</Txt>}
      {files.duplicate > 0 ? <Txt kind="note" tone="ink3">{t("doneDuplicates", { count: files.duplicate })}</Txt> : null}
      {files.refused > 0 ? <Txt kind="note" tone="warn">{t("doneRefused", { count: files.refused })}</Txt> : null}
      {album ? <Button kind="action" size="big" wide onPress={() => onOpen(album)}>{t("openAlbum")}</Button> : null}
      <Button wide onPress={onAnother}>{t("another")}</Button>
    </View>
  );
}

function Going({ state, onHide, onCancel, onResume }: Props) {
  const { t, i18n } = useTranslation("musicReleases");
  const paused = state.phase === "paused";
  const files = state.job?.files ?? [];
  const current = state.sending !== null ? files[state.sending] : null;
  // L'album paraît dès que le serveur l'a lu (premier fichier d'un lot), avec sa pochette.
  const early = releaseArrival(state.job);
  const bytes = () => t("bytes", { sent: sizeLabel(state.sentBytes, i18n.language), total: sizeLabel(state.totalBytes, i18n.language) });
  const line = paused ? t("pausedHint")
    : state.source === "bandcamp" ? t("linkReading")
    : current ? t("sendingFile", { name: current.name, index: (state.sending ?? 0) + 1, total: files.length })
    : state.totalBytes > 0 ? bytes() : "";
  return (
    <View style={st.stack}>
      <View>
        <Txt kind="strong" tone={paused ? "warn" : "ink"}>{t(`phase.${state.phase}`)}</Txt>
        {line ? <Txt kind="note" tone="ink3" lines={2} accessibilityLiveRegion="polite">{line}</Txt> : null}
      </View>
      {early ? <SheetHead art={<Artwork url={early.artworkUrl} size={56} radius={12} />} title={early.title} note={artistsOf(early)} /> : null}
      <Progress value={releaseFraction(state.job, state.sentBytes, state.totalBytes)} height={6} label={t(`phase.${state.phase}`)} />
      {files.map((file, i) => (
        <View key={file.uploadId} style={st.file}>
          <Txt kind="note" tone={i === state.sending ? "ink" : "ink2"} lines={1} style={st.name}>{file.name}</Txt>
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
