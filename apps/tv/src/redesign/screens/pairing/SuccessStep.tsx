import { memo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { useEntrance } from "../../motion/useMotion";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { DuoStage } from "../profiles/DuoStage";

/**
 * Le jumelage a réussi : « Bonsoir Nora », en très grand, et son portrait plein
 * cadre à droite (son initiale, sans photo). L'accueil s'ouvre seul deux
 * secondes plus tard (l'intégration navigue) : une ligne l'annonce, rien n'est
 * à focaliser.
 */

/** Dix-huit heures : on dit bonsoir. */
const EVENING = 18;
/** Cinq heures : on ne le dit plus. */
const MORNING = 5;

export const SuccessStep = memo(function SuccessStep({ userName, avatarUri }: { userName: string; avatarUri?: string }) {
  const { t } = useTranslation(["pairing", "settingsMobile"]);
  const skin = useSkin();
  const [hour] = useState(() => new Date().getHours());
  const greeting = hour >= EVENING || hour < MORNING ? "settingsMobile:me.evening" : "settingsMobile:me.morning";
  const arrived = useEntrance("page", 120);
  const rise = useAnimatedStyle(() => ({ opacity: arrived.value, transform: [{ translateY: 34 * (1 - arrived.value) }] }));
  return (
    <DuoStage centered subject={{ id: "paired", name: userName, color: null, uri: avatarUri }}>
      <Animated.View style={rise}>
        <DisplayTitle max={190} width={900} lines={2}>{t(greeting, { name: userName })}</DisplayTitle>
        <Text style={[styles.body, { color: skin.ink2 }]}>{t("pairing:tvPairedBody")}</Text>
        <View style={styles.next}>
          <ActivitySpinner size="small" color={skin.ink3} />
          <Text style={[styles.nextText, { color: skin.ink3 }]}>{t("pairing:redirectingHome")}</Text>
        </View>
      </Animated.View>
    </DuoStage>
  );
});

const styles = StyleSheet.create({
  body: { ...fonts.medium, fontSize: 33, lineHeight: 46, marginTop: 30, maxWidth: 760 },
  next: { flexDirection: "row", alignItems: "center", gap: 14, marginTop: 46 },
  nextText: { ...fonts.semibold, fontSize: 26, lineHeight: 36 },
});
