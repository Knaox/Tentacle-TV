import { type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { useSafeAreaInsets } from "react-native-safe-area-context";

import { PageBelow, usePageStart } from "../../components/PageBelow";
import { useSkin } from "../../theme";
import { HORIZON } from "./horizonStops";

/**
 * LE PASSAGE DE L'IMAGE À LA PAGE CLAIRE, en trois solutions, pour que Damien tranche sur pièces. L'app livrée n'en a
 * qu'une, la nappe (`PageBelow`) ; les deux autres ne vivent que dans la galerie.
 */
export type Passage = "cloth" | "horizon" | "card";
export const PASSAGES: Record<Passage, string> = { cloth: "La nappe", horizon: "L'horizon", card: "La carte" };

/** Ce qui suit la scène. */
export function PassageBelow({ kind, skin, children }: { kind?: Passage; skin: string; children: ReactNode }) {
  const { mode } = useSkin();
  if (mode === "dark" || !kind || kind === "cloth") return <PageBelow>{children}</PageBelow>;
  if (kind === "card") return <View style={st.afterCard}>{children}</View>;
  return <Horizon skin={skin}>{children}</Horizon>;
}

/** Un dégradé qui reste dans la TEINTE du film, treize arrêts, sans rien poser dedans. */
function Horizon({ skin, children }: { skin: string; children: ReactNode }) {
  return (
    <View onLayout={usePageStart()}>
      <LinearGradient colors={HORIZON[skin] ?? HORIZON.ink} style={st.horizon} />
      <View style={st.afterHorizon}>{children}</View>
    </View>
  );
}

/** La scène. `card` : une image encadrée par la page, sous l'heure. */
export function PassageScene({ kind, children }: { kind?: Passage; children: ReactNode }) {
  const { mode } = useSkin();
  const insets = useSafeAreaInsets();
  if (mode === "dark" || kind !== "card") return <>{children}</>;
  return <View style={{ paddingTop: insets.top }}><View style={st.card}>{children}</View></View>;
}

const st = StyleSheet.create({
  horizon: { height: 92 },
  afterHorizon: { marginTop: -12 },
  card: { marginHorizontal: 8, borderRadius: 36, borderCurve: "continuous", overflow: "hidden" },
  afterCard: { paddingTop: 10 },
});
