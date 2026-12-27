import { useCallback, useEffect } from "react";
import { AccessibilityInfo, ScrollView, StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { StatusBar } from "expo-status-bar";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import type { FirstRunStep } from "@tentacle-tv/core/generated/FirstRunStep";
import { Button, GiantTitle, Gutter, GutterProvider, SkinFade, Txt, useKitSize, useSkin } from "@/kit";
import { AvatarGallery } from "@/avatars/gallery/AvatarGallery";
import { ACCOUNT_TARGET } from "@/avatars/photoTarget";
import { PinSetup } from "../page/PinSetup";
import { useFamilyWords } from "../page/familyWords";
import { HomeRowsStep } from "./HomeRowsStep";

interface FirstRunPageProps {
  step: FirstRunStep;
  /** 1 à `total`. */
  position: number;
  total: number;
  onNext: (skipped: boolean) => void;
}

const WORDS: Readonly<Record<FirstRunStep, { title: string; text: string }>> = {
  pinSetup: { title: "familyMobile:firstRun.pinTitle", text: "familyMobile:firstRun.pinBody" },
  homeRows: { title: "familyMobile:firstRun.homeTitle", text: "familyMobile:firstRun.homeBody" },
  photoSetup: { title: "familyMobile:firstRun.photoTitle", text: "familyMobile:firstRun.photoBody" },
};
/** La largeur d'une page d'étape sur tablette : au milieu, comme « Vos goûts ». */
const ROOM = 620;
/** Plein dès le haut des boutons : ce qui défile dessous ne transparaît pas. */
const FOOT_AT = [0, 0.4, 1] as const;
const FOOT = [0, 1, 1] as const;

export function FirstRunPage({ step, position, total, onNext }: FirstRunPageProps) {
  const { t } = useFamilyWords();
  const { styles, mode } = useSkin();
  const { pad, width } = useKitSize();
  const { top, bottom } = useSafeAreaInsets();
  const title = t(WORDS[step].title);
  useEffect(() => { AccessibilityInfo.announceForAccessibility(title); }, [title]);
  const done = useCallback(() => onNext(false), [onNext]);
  const skip = useCallback(() => onNext(true), [onNext]);
  const side = pad ? Math.max(44, (width - ROOM) / 2) : 20;
  return (
    <GutterProvider left={side} right={side} room={width}>
      {/* L'heure suivait la page d'en dessous : blanche au-dessus d'une image, illisible sur celle-ci en clair. */}
      <StatusBar style={mode === "light" ? "dark" : "light"} />
      <Animated.View style={[StyleSheet.absoluteFill, styles.fill.bg]} />
      <ScrollView keyboardShouldPersistTaps="handled" showsVerticalScrollIndicator={false} contentContainerStyle={{ paddingTop: top + 24, paddingBottom: bottom + 120 }}>
        <Gutter>
          <Txt kind="note" tone="ink3">{t("familyMobile:firstRun.kicker", { current: position, total })}</Txt>
          <GiantTitle size="page" lines={3} style={st.title}>{title}</GiantTitle>
          <Txt tone="ink2" style={st.text}>{t(WORDS[step].text)}</Txt>
          {step === "pinSetup" ? <PinSetup hasPin={false} onDone={done} onBack={skip} />
            : step === "homeRows" ? <HomeRowsStep />
            : <AvatarGallery target={ACCOUNT_TARGET} onDone={done} />}
        </Gutter>
      </ScrollView>
      <View pointerEvents="box-none" style={[st.foot, { paddingHorizontal: side, paddingBottom: Math.max(bottom, 16) + 6 }]}>
        <SkinFade role="bg" at={FOOT_AT} alphas={FOOT} style={StyleSheet.absoluteFill} />
        {step === "homeRows"
          ? <Button kind="action" wide onPress={done} style={st.go} testID="first-run-next">{t(position === total ? "familyMobile:firstRun.finish" : "familyMobile:firstRun.next")}</Button>
          : <Button onPress={skip} testID="first-run-skip">{t("familyMobile:firstRun.skip")}</Button>}
      </View>
    </GutterProvider>
  );
}

const st = StyleSheet.create({
  title: { marginTop: 4 },
  text: { marginTop: 8, marginBottom: 26 },
  foot: { position: "absolute", left: 0, right: 0, bottom: 0, paddingTop: 44, flexDirection: "row", gap: 10 },
  go: { flex: 1 },
});
