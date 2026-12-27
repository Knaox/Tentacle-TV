import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Dot, Icon, Press, Txt, type IconName } from "@/kit";
import type { PlayerLayout } from "../screenTokens";

export interface Tool {
  key: string;
  icon: IconName;
  name: string;
  /** Ce que lit VoiceOver, quand le nom ne suffit pas. */
  label?: string;
  /** Un quart de tour : le téléphone qu'on couche. */
  turned?: boolean;
  /** Du neuf à voir : un message du groupe. */
  dot?: boolean;
  onPress: () => void;
}

/** Les outils sous la barre : debout, chaque icône porte son nom dessous ; couché, sur une ligne, à droite. */
export const Tools = memo(function Tools({ tools, layout }: { tools: readonly Tool[]; layout: PlayerLayout }) {
  const line = layout.land || layout.pad;
  const spread = !layout.land;
  // Une rangée par forme : reprise d'une forme à l'autre (le téléphone redressé, la petite fenêtre agrandie), elle gardait sur
  // Android les largeurs d'avant, et le dernier nom se coupait.
  return (
    <View key={spread ? "spread" : "right"} pointerEvents="box-none" style={[st.tools, spread ? st.spread : st.right]}>
      {tools.map((tool) => (
        <Press key={tool.key} label={tool.label ?? tool.name} onPress={tool.onPress} style={[st.tool, line ? st.line : st.column, spread && st.share]}>
          <View style={tool.turned ? st.turned : undefined}>
            <Icon name={tool.icon} size={line ? 19 : 21} color="#ffffff" />
            {tool.dot ? <Dot style={st.dot} /> : null}
          </View>
          <Txt kind={layout.pad ? "metaStrong" : line ? "buttonSmall" : "tag"} color="rgba(255, 255, 255, 0.86)" lines={1} center>{tool.name}</Txt>
        </Press>
      ))}
    </View>
  );
});

const st = StyleSheet.create({
  tools: { flexDirection: "row" },
  spread: { justifyContent: "space-between", gap: 4 },
  right: { justifyContent: "flex-end", gap: 2, marginTop: -4 },
  share: { flex: 1 },
  tool: { minHeight: 44, justifyContent: "center", alignItems: "center" },
  column: { gap: 5, paddingVertical: 6 },
  line: { flexDirection: "row", gap: 7, paddingHorizontal: 11 },
  turned: { transform: [{ rotate: "90deg" }] },
  dot: { position: "absolute", right: -3, top: -2 },
});
