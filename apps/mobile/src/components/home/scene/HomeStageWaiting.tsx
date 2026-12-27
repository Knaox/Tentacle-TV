import { StyleSheet, View } from "react-native";
import { Bone, RESUME_SHELF, Scene, useKitSize, useSceneHeight } from "@/kit";

/** La forme de la scène, le temps de la toute première réponse. */
export function HomeStageWaiting() {
  const { pad } = useKitSize();
  const height = useSceneHeight("hero");
  return (
    <Scene art={<View />} height={height} bottom={pad ? RESUME_SHELF.pad : RESUME_SHELF.phone}>
      <View accessible={false} accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
        <Bone width={pad ? 420 : 240} height={pad ? 96 : 72} radius={18} />
        <Bone width={190} height={16} radius={8} rank={1} style={st.facts} />
        <View style={st.actions}>
          <Bone width={150} height={50} radius={25} rank={2} />
          <Bone width={132} height={50} radius={25} rank={3} />
        </View>
      </View>
    </Scene>
  );
}

const st = StyleSheet.create({
  facts: { marginTop: 16, marginBottom: 18 },
  actions: { flexDirection: "row", gap: 10 },
});
