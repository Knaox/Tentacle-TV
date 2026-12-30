import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/**
 * La ligne d'état de « Pour vous », entre le héros et les étagères, quand la
 * page a encore de quoi montrer : recommandations désactivées pour le compte
 * (des suggestions générales suivent) ou démarrage à froid (le moteur
 * attend des signaux). Une phrase, pas un bouton : sur la télévision, le
 * réglage vit sur le téléphone et l'ordinateur. Non focalisable.
 */

export interface ForYouNoticeModel {
  kind: "disabled" | "cold";
  text: string;
}

export const ForYouNotice = memo(function ForYouNotice({ notice, width }: { notice: ForYouNoticeModel; width: number }) {
  const skin = useSkin();
  return (
    <View style={[styles.strip, { maxWidth: width, backgroundColor: skin.fill }]}>
      <Icon name={notice.kind === "disabled" ? "eyeOff" : "sparkles"} size={32} color={skin.key} />
      <Text style={[styles.text, { color: skin.ink2 }]} numberOfLines={2}>{notice.text}</Text>
    </View>
  );
});

const styles = StyleSheet.create({
  strip: { alignSelf: "flex-start", flexDirection: "row", alignItems: "center", gap: 22, paddingHorizontal: 30, paddingVertical: 22, borderRadius: 28 },
  text: { ...fonts.medium, fontSize: 27, lineHeight: 37, flexShrink: 1 },
});
