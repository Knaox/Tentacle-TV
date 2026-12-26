import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Press, Txt } from "@/kit";

interface GateLinkProps {
  children: string;
  onPress: () => void;
  /** Ce qui précède, en plus discret : « Vous avez déjà un compte ? » — ou le nom du serveur visé. */
  before?: string;
  center?: boolean;
}

/** Un geste second d'un écran d'entrée : du texte seul, quarante-quatre points sous le doigt. */
export function GateLink({ children, onPress, before, center }: GateLinkProps) {
  return (
    <Press label={before ? `${before} ${children}` : children} role="link" onPress={onPress} style={[st.link, center && st.center]}>
      <Txt kind="note" tone="ink3" lines={2} center={center}>
        {before ? `${before}  ` : ""}
        <Txt kind="note" tone="ink2">{children}</Txt>
      </Txt>
    </Press>
  );
}

/** Deux gestes côte à côte sous le bouton ; seul, le premier reste à gauche. */
export function GateLinks({ children }: { children: ReactNode }) {
  return <View style={st.row}>{children}</View>;
}

/** Ce qui ne va pas, ou ce qui vient d'arriver : une phrase au-dessus du bouton, dite à voix haute. */
export function GateNotice({ children, tone = "bad" }: { children: string; tone?: "bad" | "ink2" }) {
  return (
    <View accessible accessibilityRole="alert" accessibilityLiveRegion="polite">
      <Txt kind="note" tone={tone}>{children}</Txt>
    </View>
  );
}

const st = StyleSheet.create({
  row: { flexDirection: "row", flexWrap: "wrap", justifyContent: "space-between", columnGap: 20, marginTop: -6 },
  link: { minHeight: 44, justifyContent: "center" },
  center: { alignSelf: "center" },
});
