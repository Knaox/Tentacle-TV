/** Une ligne qu'on coche parmi d'autres ; verrouillée, elle dit où elle en est à la place de sa case. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { Icon, Press, Tag, Txt, useSkin, type TagTone } from "@/kit";
import { haptic } from "@/utils/haptics";

interface CheckLineProps {
  title: string;
  note?: string | null;
  on: boolean;
  /** Elle ne se coche pas ; `said` dit pourquoi, dans une étiquette. */
  locked: boolean;
  said?: string | null;
  tone?: TagTone;
  onPress: () => void;
}

export const CheckLine = memo(function CheckLine({ title, note, on, locked, said, tone = "ok", onPress }: CheckLineProps) {
  const { styles } = useSkin();
  const under = note && note !== said ? note : null;
  const spoken = [title, under, said].filter(Boolean).join(", ");
  const words = (
    <View style={st.words}>
      <Txt kind="row" tone={locked ? "ink3" : "ink"}>{title}</Txt>
      {under ? <Txt kind="note" tone="ink3">{under}</Txt> : null}
    </View>
  );
  if (locked) return <View accessible accessibilityLabel={spoken} style={st.line}>{words}{said ? <View><Tag tone={tone}>{said}</Tag></View> : null}</View>;
  return (
    <Press role="checkbox" state={{ checked: on }} label={spoken} scale={0.985} onPress={() => { haptic("select"); onPress(); }} style={st.line}>
      {words}
      {on ? <Icon name="check_circle-fill" size={24} tone="key" /> : <Animated.View style={[st.ring, styles.edge.rim2]} />}
    </Press>
  );
});

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 12, minHeight: 56, paddingVertical: 8 },
  words: { flex: 1, minWidth: 0 },
  // Vide, le rond n'a pas de coche : une coche grise se lirait comme choisie.
  ring: { width: 21, height: 21, margin: 1.5, borderRadius: 11, borderWidth: 1.8 },
});
