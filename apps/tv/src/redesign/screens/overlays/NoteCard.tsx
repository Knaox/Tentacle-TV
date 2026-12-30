import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { Icon, type IconName } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { raised } from "../shared/typeset";

/**
 * L'AVIS : un signe, une ligne en gras, une phrase, sur l'aplat `bg2` de la
 * peau. En haut à droite (`NoteStack`), il ne prend JAMAIS le focus et ne se
 * ferme d'aucun geste : il s'en va seul. Le même pour un message de
 * l'administrateur, un jumelage expiré, un profil refusé.
 */
export interface NoteCardProps {
  icon: IconName;
  title: string;
  text?: string;
  titleLines?: number;
  textLines?: number;
}

/** Sa place, et l'écart entre deux avis. */
export const NOTE = { top: 54, right: 60, width: 640, gap: 36 } as const;

export const NoteCard = memo(function NoteCard({ icon, title, text, titleLines = 3, textLines = 6 }: NoteCardProps) {
  const skin = useSkin();
  return (
    <View style={[styles.card, { backgroundColor: skin.bg2 }]}>
      <Icon name={icon} size={31.2} color={skin.ink} />
      <View style={styles.texts}>
        <Text style={[styles.title, { color: skin.ink }]} numberOfLines={titleLines}>{title}</Text>
        {text ? <Text style={[styles.text, { color: skin.ink2 }]} numberOfLines={textLines}>{text}</Text> : null}
      </View>
    </View>
  );
});

const LINE = 36.92;

const styles = StyleSheet.create({
  card: { width: NOTE.width, flexDirection: "row", alignItems: "flex-start", gap: 22, paddingVertical: 24, paddingHorizontal: 30, borderRadius: 28, borderCurve: "circular" },
  texts: { flex: 1 },
  title: raised({ ...fonts.bold, fontSize: 26, lineHeight: LINE }),
  text: raised({ ...fonts.medium, fontSize: 26, lineHeight: LINE }),
});
