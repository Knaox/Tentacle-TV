/** Octave mobile — verser un album ou des fichiers dans une playlist : l'envoi, l'ajout, la fin, ou ce qui l'arrête. */
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { OctaveIntoView } from "@tentacle-tv/core/generated/octave/OctaveIntoView";
import type { OctaveReleaseView } from "@tentacle-tv/core/generated/octave/OctaveReleaseView";
import { Button, Spinner, Title, Txt } from "@/kit";
import { ReleaseProgressView } from "../../../releases/ReleaseProgressView";

interface Props {
  state: OctaveIntoView;
  release: OctaveReleaseView | null;
  onHide: () => void;
  onCancel: () => void;
  onResume: () => void;
  onOpen: (playlistId: string) => void;
  onRetry: () => void;
}

const noop = () => undefined;

export function IntoStatusView({ state, release, onHide, onCancel, onResume, onOpen, onRetry }: Props) {
  const { t } = useTranslation("musicImport");
  const { t: tr } = useTranslation("musicReleases");
  const { phase, result } = state;
  if ((phase === "files" || phase === "paused") && release) return <ReleaseProgressView state={release} onHide={onHide} onCancel={onCancel} onResume={onResume} onOpen={noop} onAnother={noop} />;
  if (phase === "files" || phase === "paused" || phase === "filling") {
    return (
      <View style={st.waiting} accessibilityLiveRegion="polite">
        <Spinner />
        <View style={st.words}>
          <Txt kind="strong">{t(phase === "filling" ? "filling" : "sending")}</Txt>
          {state.label ? <Txt kind="note" tone="ink3" lines={1}>{state.label}</Txt> : null}
        </View>
      </View>
    );
  }
  if (phase === "done" && result) {
    return (
      <>
        <Title size="item">{t("doneTitle", { name: result.name })}</Title>
        <Txt tone="ink2">{t("intoDone", { count: result.added, name: result.name })}</Txt>
        {result.pending > 0 ? <Txt tone="ink3">{t("intoPending", { count: result.pending })}</Txt> : null}
        {result.refused > 0 ? <Txt tone="warn">{t("intoRefused", { count: result.refused })}</Txt> : null}
        <Button kind="action" size="big" wide onPress={() => onOpen(result.playlistId)}>{t("open")}</Button>
      </>
    );
  }
  // Un refus de la chaîne des sorties a ses mots là-bas ; ceux de l'ajout, ici.
  const failure = state.failure ?? "failed";
  return (
    <>
      <Txt tone="bad" accessibilityRole="alert">{failure === "empty" || failure === "failed" || failure === "network" ? t(`intoFailure.${failure}`) : tr(`refusal.${failure}`)}</Txt>
      <Button kind="action" size="big" wide onPress={onRetry}>{t("retry")}</Button>
    </>
  );
}

const st = StyleSheet.create({
  waiting: { flexDirection: "row", alignItems: "center", gap: 14, minHeight: 72 },
  words: { flex: 1, minWidth: 0, gap: 2 },
});
