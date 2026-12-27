import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { RoundButton, useKitSize } from "@/kit";

/** Les deux gestes de l'écran, en verre, dans les coins : gérer la famille, et s'en aller quand on vient d'un profil. */
export const WhoCorners = memo(function WhoCorners({ onManage, onCancel }: { onManage?: () => void; onCancel?: () => void }) {
  const { t } = useTranslation("profilePicker");
  const { top } = useSafeAreaInsets();
  const { pad } = useKitSize();
  const place = { top: top + (pad ? 12 : 4) };
  const side = pad ? 22 : 16;
  return (
    <>
      {onManage ? (
        <Animated.View entering={FadeIn.delay(180)} exiting={FadeOut.duration(120)} style={[st.corner, place, onCancel ? { left: side } : { right: side }]}>
          <RoundButton kind="glass" size={44} icon="user_gear-regular" label={t("manageProfiles")} onPress={onManage} testID="who-manage" />
        </Animated.View>
      ) : null}
      {onCancel ? (
        <Animated.View entering={FadeIn.delay(180)} exiting={FadeOut.duration(120)} style={[st.corner, place, { right: side }]}>
          <RoundButton kind="glass" size={44} icon="x-bold" label={t("switcher.cancel")} onPress={onCancel} testID="who-cancel" />
        </Animated.View>
      ) : null}
    </>
  );
});

const st = StyleSheet.create({
  corner: { position: "absolute", zIndex: 5 },
});
