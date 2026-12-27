import { StyleSheet, View } from "react-native";
import Animated, { FadeInUp, FadeOutUp } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button } from "@/kit";
import { useShellInsets } from "@/kit/shell";

/** Une page recalculée attend : rien ne bouge sous les yeux, on l'affiche d'un appui. */
export function NewerPill({ onPress }: { onPress: () => void }) {
  const { t } = useTranslation();
  const { top, left } = useShellInsets();
  return (
    <View pointerEvents="box-none" style={[st.place, { top: top + 6, left }]}>
      <Animated.View entering={FadeInUp.duration(220)} exiting={FadeOutUp.duration(160)}>
        <Button kind="glass" size="small" icon="arrows_clockwise-regular" label={t("reco:newerShowAria")} onPress={onPress}>{t("reco:newerAvailable")}</Button>
      </Animated.View>
    </View>
  );
}

const st = StyleSheet.create({ place: { position: "absolute", right: 0, alignItems: "center" } });
