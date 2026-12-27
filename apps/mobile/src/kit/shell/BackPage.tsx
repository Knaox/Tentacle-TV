/**
 * Une page rangée sous un onglet : son retour en haut, ce qui défile dessous. Le voile de l'en-tête, à la couleur de la
 * page, efface ce qui passe sous l'heure et sous le retour avant de s'y mêler.
 */
import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { Button } from "../components/Button";
import { ScreenScroll } from "../navigation/ScreenScroll";
import { SkinProvider, useGutters } from "../theme";
import { HeaderVeil } from "./HeaderVeil";
import { useOwnPage } from "./pageUnder";

const BACK = { gap: 6, height: 40, foot: 16 } as const;

interface BackPageProps {
  /** Où mène le retour : le nom de l'onglet. */
  back: { label: string; onPress: () => void };
  children: ReactNode;
}

export function BackPage(props: BackPageProps) {
  return <SkinProvider><Page {...props} /></SkinProvider>;
}

function Page({ back, children }: BackPageProps) {
  const { left } = useGutters();
  const page = useOwnPage();
  const top = Math.max(useSafeAreaInsets().top, 16) + BACK.gap;
  return (
    <>
      <ScreenScroll contentContainerStyle={{ paddingTop: top + BACK.height + BACK.foot }}>{children}</ScreenScroll>
      <HeaderVeil page={page} />
      <View style={[st.back, { top, left: left - 4 }]}>
        <Button kind="glass" size="small" icon="arrow_left-bold" onPress={back.onPress} style={st.pill}>{back.label}</Button>
      </View>
    </>
  );
}

const st = StyleSheet.create({
  // Au-dessus du voile (20).
  back: { position: "absolute", zIndex: 21 },
  pill: { height: BACK.height, borderRadius: BACK.height / 2 },
});
