import { StyleSheet, View } from "react-native";
import { Bone, Gutter, PageBelow, Scene, WaitingRail, useKitSize, useSceneHeight } from "@/kit";

/** La forme de la page, le temps de la toute première réponse. */
export function ForYouWaiting() {
  const { pad } = useKitSize();
  const height = useSceneHeight("page");
  return (
    <>
      <Scene art={<View />} height={height}>
        <Bone width={130} height={16} radius={8} />
        <Bone width={pad ? 420 : 250} height={pad ? 110 : 84} radius={18} rank={1} style={st.title} />
        <Bone width={280} height={16} radius={8} rank={2} style={st.why} />
        <Bone width={210} height={50} radius={25} rank={3} />
      </Scene>
      <PageBelow><Gutter style={st.rows}><Bone width={220} height={24} rank={1} style={st.head} /><WaitingRail width={pad ? 150 : 122} height={pad ? 225 : 183} /></Gutter></PageBelow>
    </>
  );
}

const st = StyleSheet.create({
  title: { marginVertical: 12 },
  why: { marginBottom: 18 },
  rows: { paddingTop: 34 },
  head: { marginBottom: 16 },
});
