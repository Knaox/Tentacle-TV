/** La tête d'une page qui arrive, à sa taille : l'image, le nom, les gestes. Celle d'où l'on vient tient déjà la place de l'image. */
import { StyleSheet, View } from "react-native";
import { Bone, useContentWidth, useKitSize } from "@/kit";

export function HeadWaiting({ round }: { round?: boolean }) {
  const { pad, wide, height } = useKitSize();
  const width = useContentWidth();
  const size = pad ? (wide ? 270 : 220) : Math.min(240, Math.round(width * 0.6), Math.round(height * 0.27));
  return (
    <View style={[pad ? st.beside : null, st.head]}>
      {round ? null : <Bone width={size} height={size} radius={22} style={pad ? undefined : st.above} />}
      <View style={st.words}>
        <Bone width="70%" height={pad ? 60 : 46} radius={12} />
        <Bone width="46%" height={14} radius={7} />
        <Bone height={50} radius={25} width={pad ? 240 : "100%"} />
      </View>
    </View>
  );
}

const st = StyleSheet.create({
  head: { marginBottom: 18 },
  beside: { flexDirection: "row", alignItems: "flex-end", gap: 36 },
  above: { alignSelf: "center", marginBottom: 20 },
  words: { flexGrow: 1, gap: 14 },
});
