import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import { NO_SCENE, RoundButton, SkinProvider, Txt, useGutters, useKitSize, useSkin, type SkinFace } from "@/kit";
import { useScreenBack } from "@/kit/navigation";
import { HeaderVeil } from "@/kit/shell/HeaderVeil";
import { useInkOver, useOwnPage } from "@/kit/shell/pageUnder";
import { HEADER, headerFootprint } from "@/kit/shell/useShellInsets";

interface FicheBarProps {
  title: string;
  /** La peau de la fiche : les verres la portent, sombre sur l'image, celle de la page ensuite. */
  face: SkinFace | undefined;
  /** Ouvre la feuille des gestes ; absente : rien à y mettre encore. */
  onMore?: () => void;
}

/**
 * Le haut d'une fiche : revenir, et tous les gestes. Deux petits verres qui suivent ce qui passe dessous, sombres sur
 * l'image, clairs sur la page. Le nom y vient quand celui de la scène est parti.
 */
export const FicheBar = memo(function FicheBar({ title, face, onMore }: FicheBarProps) {
  const { t } = useTranslation("titleMobile");
  const { back } = useScreenBack();
  const { pad } = useKitSize();
  const { left, right } = useGutters();
  const { mode } = useSkin();
  const top = useSafeAreaInsets().top;
  const page = useOwnPage();
  const height = headerFootprint(top, false);
  const over = useInkOver(page, height - HEADER.foot - HEADER.height / 2) === "light" && mode === "light";
  const name = useAnimatedStyle(() => {
    const { at } = page.edge.value;
    const from = (at === NO_SCENE ? 320 : at) - height - 24;
    return { opacity: Math.min(1, Math.max(0, (page.scrollY.value - from) / 40)) };
  }, [page.edge, page.scrollY, height]);
  return (
    <>
      <HeaderVeil page={page} />
      <SkinProvider mode={over ? "dark" : mode} face={face}>
        <View pointerEvents="box-none" style={[st.row, { top: height - HEADER.height - HEADER.foot, left: pad ? left - 8 : 16, right: pad ? right - 8 : 16 }]}>
          <RoundButton kind="glass" size={HEADER.height} icon="arrow_left-bold" label={t("back")} onPress={back} />
          <Animated.View pointerEvents="none" style={[st.name, name]} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
            <Txt kind="strong" lines={1} center>{title}</Txt>
          </Animated.View>
          {onMore ? <RoundButton kind="glass" size={HEADER.height} icon="dots_three-bold" label={t("moreGestures")} onPress={onMore} /> : <View style={st.room} />}
        </View>
      </SkinProvider>
    </>
  );
});

const st = StyleSheet.create({
  row: { position: "absolute", zIndex: 21, flexDirection: "row", alignItems: "center", gap: 12 },
  name: { flex: 1, minWidth: 0 },
  room: { width: HEADER.height },
});
