import { memo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { PAIRING_CONTINUE_KEY } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { DUO_WIDTH, DuoStage } from "../profiles/DuoStage";
import type { StageRect } from "../profiles/PortraitFrame";
import { greetingKey } from "../shared/greeting";

/**
 * Le jumelage a réussi : « Bonsoir Nora », en très grand, et son portrait plein
 * cadre à droite (son initiale, sans photo) — venu, sur Apple TV, de la feuille
 * que tenait la mascotte (`from`). « Continuer » entre dans l'app.
 */
export const SuccessStep = memo(function SuccessStep({ userName, avatarUri, from, onContinue }: {
  userName: string;
  avatarUri?: string;
  from?: StageRect;
  onContinue?: () => void;
}) {
  const { t } = useTranslation(["pairing", "settingsMobile"]);
  const skin = useSkin();
  const [greeting] = useState(() => greetingKey(new Date()));
  return (
    <DuoStage top={330} from={from} subject={{ id: "paired", name: userName, color: null, uri: avatarUri }}>
      <DisplayTitle max={190} width={DUO_WIDTH} lines={2} style={styles.title}>{t(greeting, { name: userName })}</DisplayTitle>
      <Text style={[styles.body, { color: skin.ink2 }]}>{t("pairing:tvPairedBody")}</Text>
      <View style={styles.actions}>
        <PillButton variant="brand" label={t("pairing:tvContinue")} focusKey={PAIRING_CONTINUE_KEY} onPress={onContinue} />
      </View>
    </DuoStage>
  );
});

const styles = StyleSheet.create({
  title: { marginBottom: 26 },
  body: { ...fonts.medium, fontSize: 33, lineHeight: 46.86, marginBottom: 46 },
  actions: { flexDirection: "row" },
});
