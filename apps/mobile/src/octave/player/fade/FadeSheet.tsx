/**
 * Le fondu entre deux titres, et ce qui se passe quand la file est finie. Les deux réglages de l'appareil, ceux de la page
 * Réglages d'Octave : le moteur les écrit et les applique aussitôt, même pendant l'écoute.
 */
import { memo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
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
  // Ses bornes et sa durée d'office sont au moteur.
  const limits = useCoreQuery({ domain: "octave", type: "crossfadeLimits" }).data;
  const suggests = useCoreFeature("octave.continuous");
  const continuous = useContinuous();
  const ms = useCrossfadeMs();
  const on = ms > 0;
  // Rallumé, il reprend la durée qu'il avait.
  const last = useRef(ms);
  if (on) last.current = ms;
  const kept = last.current || (limits?.defaultMs ?? 0);
  const seconds = Math.round(kept / 1000);
  const said = t("crossfade.seconds", { count: seconds });
  return (
    <SheetBody>
      <Title size="card">{tMusic("listening.fade")}</Title>
      <Txt kind="note" tone="ink2" style={st.note}>{tMusic("listening.fadeNote")}</Txt>
      <SwitchRow title={t("crossfade.label")} on={on} disabled={!limits} onChange={(wanted) => setCrossfadeMs(wanted ? kept : 0)} />
      <View style={st.length}>
        <Txt kind="row" tone={on ? "ink" : "ink3"}>{t("crossfade.duration")}</Txt>
        <Txt kind="strong" tone={on ? "ink" : "ink3"} num>{said}</Txt>
      </View>
      <Slider value={seconds} min={limits?.minS ?? seconds} max={limits?.maxS ?? seconds} step={1} disabled={!on || !limits} label={t("crossfade.duration")} spoken={said} onDone={(value) => setCrossfadeMs(value * 1000)} />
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
