import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { Icon, type IconName } from "../../icons/Icon";
import { fonts } from "../../theme/tokens";
import { PLAYER } from "./surfaces";
import { READABLE } from "../../text/readable";

/**
 * L'avis du lecteur, en haut à droite, comme ceux de l'app : ce qu'il dit sans
 * rien demander — un serveur qui ne répond plus pendant que la lecture
 * continue, une qualité réduite, une erreur de lecture. Jamais focalisable.
 */

export interface PlayerNoticeProps {
  icon: IconName;
  /** La couleur du signe : elle dit s'il faut s'inquiéter. */
  tint?: string;
  title: string;
  detail?: string;
  /** Un avis qui s'en va seul : « Disparaît dans 7 s ». */
  countdown?: string;
  /** 0 → 1 : son entrée, puis sa sortie (`Presented`). */
  appear?: SharedValue<number>;
}

export const PlayerNotice = memo(function PlayerNotice({ icon, tint = PLAYER.ink, title, detail, countdown, appear }: PlayerNoticeProps) {
  const enter = useAnimatedStyle(() => {
    const p = appear ? appear.value : 1;
    return { opacity: p, transform: [{ translateX: 24 * (1 - p) }] };
  });
  return (
    <Animated.View pointerEvents="none" style={[styles.notice, enter]}>
      <Icon name={icon} size={36} color={tint} filled />
      <View style={styles.texts} {...READABLE} accessibilityLiveRegion="polite">
        <Text style={styles.title} numberOfLines={2}>{title}</Text>
        {detail ? <Text style={styles.detail} numberOfLines={3}>{detail}</Text> : null}
        {countdown ? <Text style={styles.countdown} numberOfLines={1}>{countdown}</Text> : null}
      </View>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  notice: {
    position: "absolute", top: 54, right: 60, width: 640, flexDirection: "row", alignItems: "flex-start", gap: 22,
    paddingVertical: 24, paddingHorizontal: 30, borderRadius: 28, backgroundColor: PLAYER.bg2,
  },
  texts: { flex: 1 },
  title: { ...fonts.text[650], fontSize: 26, lineHeight: 36, color: PLAYER.ink },
  detail: { ...fonts.text[500], fontSize: 26, lineHeight: 36, color: PLAYER.ink2, fontVariant: ["tabular-nums"] },
  countdown: { ...fonts.text[500], fontSize: 23, lineHeight: 32, marginTop: 4, color: PLAYER.ink3, fontVariant: ["tabular-nums"] },
});
