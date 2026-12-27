/**
 * Le fondu entre deux titres, et ce qui se passe quand la file est finie. Les deux réglages de l'appareil, ceux de la page
 * Réglages d'Octave : le moteur les écrit et les applique aussitôt, même pendant l'écoute.
 */
import { memo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useServerCapability } from "@tentacle-tv/api-client";
import { CROSSFADE_DEFAULT_MS, CROSSFADE_MAX_S, CROSSFADE_MIN_S } from "@tentacle-tv/shared/octave";
import { Button, Divider, Slider, SwitchRow, Title, Txt } from "@/kit";
import { SheetBody } from "@/kit/shell";
import { setContinuous, setCrossfadeMs, useContinuous, useCrossfadeMs } from "../musicSettings";

/** « Fondu 6 s », « Fondu coupé » : l'état se lit sans ouvrir la feuille. */
export const FadeButton = memo(function FadeButton({ onPress }: { onPress: () => void }) {
  const { t } = useTranslation("octaveShell");
  const ms = useCrossfadeMs();
  const text = ms > 0 ? t("crossfade.chipOn", { count: Math.round(ms / 1000) }) : t("crossfade.chipOff");
  return <Button size="small" icon="intersect-regular" onPress={onPress} hint={t("crossfade.section")}>{text}</Button>;
});

export const FadeSheet = memo(function FadeSheet() {
  const { t } = useTranslation("octaveShell");
  const { t: tMusic } = useTranslation("music");
  const suggests = useServerCapability("music.suggestions");
  const continuous = useContinuous();
  const ms = useCrossfadeMs();
  const on = ms > 0;
  // Rallumé, il reprend la durée qu'il avait.
  const last = useRef(on ? ms : CROSSFADE_DEFAULT_MS);
  if (on) last.current = ms;
  const seconds = Math.round(last.current / 1000);
  const said = t("crossfade.seconds", { count: seconds });
  return (
    <SheetBody>
      <Title size="card">{tMusic("listening.fade")}</Title>
      <Txt kind="note" tone="ink2" style={st.note}>{tMusic("listening.fadeNote")}</Txt>
      <SwitchRow title={t("crossfade.label")} on={on} onChange={(wanted) => setCrossfadeMs(wanted ? last.current : 0)} />
      <View style={st.length}>
        <Txt kind="row" tone={on ? "ink" : "ink3"}>{t("crossfade.duration")}</Txt>
        <Txt kind="strong" tone={on ? "ink" : "ink3"} num>{said}</Txt>
      </View>
      <Slider value={seconds} min={CROSSFADE_MIN_S} max={CROSSFADE_MAX_S} step={1} disabled={!on} label={t("crossfade.duration")} spoken={said} onDone={(value) => setCrossfadeMs(value * 1000)} />
      {suggests ? (
        <>
          <Divider style={st.divider} />
          <SwitchRow title={tMusic("suggestions.continuous.label")} note={tMusic("suggestions.continuous.hint")} on={continuous} onChange={setContinuous} />
        </>
      ) : null}
    </SheetBody>
  );
});

const st = StyleSheet.create({
  note: { marginTop: 8, marginBottom: 8 },
  length: { flexDirection: "row", justifyContent: "space-between", alignItems: "center", marginTop: 6 },
  divider: { marginTop: 10, marginBottom: 4 },
});
