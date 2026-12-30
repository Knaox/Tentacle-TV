import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { Icon, type IconName } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/**
 * L'AVIS : un signe, une ligne en gras, une phrase, sur l'aplat `bg2` de la
 * peau. En haut à droite, il ne prend JAMAIS le focus et ne se ferme d'aucun
 * geste : il s'en va seul. Le même pour un geste qui vient d'aboutir, un
 * message de l'administrateur, un jumelage expiré.
 */
export interface NoteCardProps {
  icon: IconName;
  iconColor?: string;
  title: string;
  text?: string;
  titleLines?: number;
  textLines?: number;
}

/** Sa place et sa taille : à qui en pose un. */
export const NOTE = { top: 54, right: 60, width: 640, gap: 18, padY: 24, titleLine: 36, textLine: 37 } as const;

export const NoteCard = memo(function NoteCard({ icon, iconColor, title, text, titleLines = 3, textLines = 6 }: NoteCardProps) {
  const skin = useSkin();
  return (
    <View style={[styles.card, { backgroundColor: skin.bg2 }]}>
      <Icon name={icon} size={34} color={iconColor ?? skin.ink} />
      <View style={styles.texts}>
        <Text style={[styles.title, { color: skin.ink }]} numberOfLines={titleLines}>{title}</Text>
        {text ? <Text style={[styles.text, { color: skin.ink2 }]} numberOfLines={textLines}>{text}</Text> : null}
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  card: { width: NOTE.width, flexDirection: "row", alignItems: "flex-start", gap: 22, paddingVertical: NOTE.padY, paddingHorizontal: 30, borderRadius: 28 },
  texts: { flex: 1 },
  title: { ...fonts.bold, fontSize: 26, lineHeight: NOTE.titleLine },
  text: { ...fonts.medium, fontSize: 26, lineHeight: NOTE.textLine },
});
