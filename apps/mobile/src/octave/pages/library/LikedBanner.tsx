/** Octave mobile — « Titres likés », en tête de la bibliothèque : le violet et le rose d'Octave, d'un appui. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Icon, Press, Title } from "@/kit";
import { useOctaveNav } from "../env/nav";
import { LikedArt } from "../ui/LikedArt";

export const LikedBanner = memo(function LikedBanner() {
  const { t } = useTranslation("music");
  const nav = useOctaveNav();
  return (
    <Press label={t("liked.title")} onPress={nav.liked} scale={0.98}>
      <LikedArt style={st.banner}>
        <View style={st.row}>
          <Icon name="heart-fill" size={24} color="#ffffff" />
          <Title size="section" tone="onAction" lines={1} style={st.name}>{t("liked.title")}</Title>
          <Icon name="caret_right-bold" size={16} color="#ffffff" />
        </View>
      </LikedArt>
    </Press>
  );
});

const st = StyleSheet.create({
  banner: { height: 72, borderRadius: 24, maxWidth: 720 },
  row: { width: "100%", flexDirection: "row", alignItems: "center", gap: 16, paddingHorizontal: 20 },
  name: { flex: 1 },
});
