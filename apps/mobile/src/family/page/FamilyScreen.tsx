import { useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { Button, GiantTitle, Gutter, SkinProvider, useGutters } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { FamilyBody } from "./FamilyPane";

const BACK = { gap: 6, height: 40, foot: 16 } as const;

/** « Famille » : qui en fait partie, et tout ce qu'on peut y faire. La même page avec un serveur et en direct. */
export function FamilyScreen() {
  return <SkinProvider><Page /></SkinProvider>;
}

function Page() {
  const { t } = useTranslation(["familyWeb", "nav"]);
  const { back } = useScreenBack();
  const { left } = useGutters();
  const top = Math.max(useSafeAreaInsets().top, 16) + BACK.gap;
  const gone = useCallback(() => back(), [back]);
  return (
    <>
      <ScreenScroll contentContainerStyle={{ paddingTop: top + BACK.height + BACK.foot }}>
        <Gutter>
          <GiantTitle size="page">{t("familyWeb:nav")}</GiantTitle>
          <FamilyBody onGone={gone} />
        </Gutter>
      </ScreenScroll>
      <View style={[st.back, { top, left: left - 4 }]}>
        <Button kind="glass" size="small" icon="arrow_left-bold" onPress={back} style={st.pill}>{t("nav:me")}</Button>
      </View>
    </>
  );
}

const st = StyleSheet.create({
  back: { position: "absolute", zIndex: 2 },
  pill: { height: BACK.height, borderRadius: BACK.height / 2 },
});
