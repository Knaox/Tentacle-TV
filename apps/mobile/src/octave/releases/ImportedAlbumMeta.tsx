/** Octave mobile — ce que dit la tête d'une sortie IMPORTÉE : qu'elle l'est, et d'où elle vient (son lien, s'il y en a un). */
import { Linking, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Tag, TextLink } from "@/kit";

export function ImportedTag() {
  const { t } = useTranslation("musicReleases");
  return <View accessible accessibilityLabel={t("badgeHint")} style={st.tag}><Tag>{t("badge")}</Tag></View>;
}

export function ImportedAlbumMeta({ sourceUrl }: { sourceUrl: string | null }) {
  const { t } = useTranslation("musicReleases");
  const source = sourceUrl && /^https:\/\//i.test(sourceUrl) ? sourceUrl : null;
  return (
    <View style={st.row}>
      <ImportedTag />
      {source ? <TextLink onPress={() => void Linking.openURL(source)}>{t("viewOnBandcamp")}</TextLink> : null}
    </View>
  );
}

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 14, flexWrap: "wrap" },
  tag: { alignSelf: "flex-start" },
});
