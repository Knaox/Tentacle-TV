import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { Icon, Press, useKitSize } from "@/kit";

/** S'en aller quand on vient d'un profil. Un rond sombre et plein, une croix blanche : elle se lit sur n'importe quel portrait, clair ou chargé. */
export const WhoCorners = memo(function WhoCorners({ onCancel }: { onCancel?: () => void }) {
  const { t } = useTranslation("profilePicker");
  const { top } = useSafeAreaInsets();
  const { pad } = useKitSize();
  if (!onCancel) return null;
  return (
    <Animated.View entering={FadeIn.delay(180)} exiting={FadeOut.duration(120)} style={[st.corner, { top: top + (pad ? 12 : 4), right: pad ? 22 : 16 }]}>
      <Press label={t("switcher.cancel")} onPress={onCancel} testID="who-cancel">
        <View style={st.disc}><Icon name="x-bold" size={18} color="#ffffff" /></View>
      </Press>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  corner: { position: "absolute", zIndex: 5 },
  disc: {
    width: 44, height: 44, borderRadius: 22, alignItems: "center", justifyContent: "center",
    backgroundColor: "rgba(16, 12, 22, 0.72)", borderWidth: StyleSheet.hairlineWidth, borderColor: "rgba(255, 255, 255, 0.34)",
  },
});
