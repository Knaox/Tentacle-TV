import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Icon, Press, Title, Txt, useSkin, type IconName } from "@/kit";

interface DoorCardProps {
  icon: IconName;
  title: string;
  note: string;
  onPress: () => void;
}

/** Une porte : un signe, un nom, ce qu'on trouve derrière. */
export const DoorCard = memo(function DoorCard({ icon, title, note, onPress }: DoorCardProps) {
  const { styles } = useSkin();
  return (
    <Press label={`${title}, ${note}`} scale={0.985} onPress={onPress} style={st.card}>
      <Animated.View style={[StyleSheet.absoluteFill, st.fill, styles.fill.bg1]} />
      <Icon name={icon} size={28} tone="key" />
      <View style={st.words}>
        <Title size="section">{title}</Title>
        <Txt kind="note" tone="ink2">{note}</Txt>
      </View>
    </Press>
  );
});

const st = StyleSheet.create({
  card: { flexDirection: "row", alignItems: "center", gap: 16, padding: 18, minHeight: 88 },
  fill: { borderRadius: 22 },
  words: { flex: 1, gap: 3 },
});
