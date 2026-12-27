/** Qui je suis : ma photo en grand, mon nom posé dessus, et « Changer de profil » quand il y en a d'autres. Sans photo, ma couleur. */
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { useTranslation } from "react-i18next";
import type { HandheldHere } from "@tentacle-tv/core/generated/HandheldHere";
import { useMyFace } from "@/family/face/useMyFace";
import { faceSource } from "@/family/face/faceSource";
import { openProfileSwitcher } from "@/family/profiles/profileSwitcherStore";
import { Button, GiantTitle, Icon, Scene, Txt, useKitSize } from "@/kit";

/** Le bouton est à côté du nom : à lui, ce que le nom laisse. */
const BESIDE = 170;

export function MeHead({ here, canSwitch }: { here: HandheldHere | undefined; canSwitch: boolean }) {
  const { t } = useTranslation(["settingsMobile", "profile"]);
  const face = useMyFace();
  const { width, height } = useKitSize();
  const tall = Math.round(Math.min(width * 0.78, height * 0.4));
  const name = here?.name ?? face?.name ?? "";
  const stops = face?.colorStops;
  const art = face?.photoUrl ? undefined : (
    <LinearGradient colors={stops ? [stops[0], stops[1]] : ["#6d3bd1", "#c03a8f"]} start={{ x: 0, y: 0 }} end={{ x: 1, y: 1 }} style={StyleSheet.absoluteFill} />
  );
  return (
    <Scene picture={face?.photoUrl ? faceSource(face.photoUrl) : null} art={art} focus={FACE} height={tall} bottom={16}>
      <View style={st.row}>
        <View style={st.name}>
          <GiantTitle size="page" max={64} lines={1} width={width - 40 - (canSwitch ? BESIDE : 0)}>{name}</GiantTitle>
          {here ? <Txt kind="note" tone="ink2" lines={1}>{here.server}</Txt> : null}
        </View>
        {canSwitch ? (
          <Button kind="glass" size="small" onPress={openProfileSwitcher} after={<Icon name="caret_right-bold" size={11} />} style={st.switch}>{t("settingsMobile:account.switchProfile")}</Button>
        ) : null}
      </View>
    </Scene>
  );
}

/** Un visage est au tiers de la photo. */
const FACE = { x: 0.5, y: 0.3 } as const;

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "flex-end", justifyContent: "space-between", gap: 10 },
  name: { flex: 1, minWidth: 0, gap: 2 },
  switch: { height: 40, borderRadius: 20, flexShrink: 0 },
});
