import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { Button, Gutter, GutterProvider, SkinProvider, useContentWidth, useGutters } from "@/kit";
import { ScreenScroll, useScreenBack } from "@/kit/navigation";
import { AvatarGallery } from "./gallery/AvatarGallery";
import { ACCOUNT_TARGET } from "./photoTarget";

const BACK = 40;
const ROOM = 720;

/** « Votre photo » : la page du compte ouvert, son portrait en tête. */
export function AvatarsScreen() {
  return <SkinProvider><Page /></SkinProvider>;
}

function Page() {
  const { t } = useTranslation("nav");
  const { back } = useScreenBack();
  const { left, right } = useGutters();
  // Une page large se resserre au milieu : la troupe reste sous les yeux, pas d'un bord à l'autre.
  const spare = Math.max(0, (useContentWidth() - ROOM) / 2);
  const top = Math.max(useSafeAreaInsets().top, 16) + 6;
  return (
    <>
      <ScreenScroll contentContainerStyle={{ paddingTop: top + BACK + 16 }}>
        <GutterProvider left={left + spare} right={right + spare}><Gutter><AvatarGallery target={ACCOUNT_TARGET} onDone={back} /></Gutter></GutterProvider>
      </ScreenScroll>
      <View style={[st.back, { top, left: left - 4 }]}>
        <Button kind="glass" size="small" icon="arrow_left-bold" onPress={back} style={st.pill}>{t("me")}</Button>
      </View>
    </>
  );
}

const st = StyleSheet.create({
  back: { position: "absolute", zIndex: 2 },
  pill: { height: BACK, borderRadius: BACK / 2 },
});
