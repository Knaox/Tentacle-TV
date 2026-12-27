import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { useTranslation } from "react-i18next";
import { RoundButton, Title, Txt } from "@/kit";
import { PlayerClock } from "../../chrome/PlayerClock";
import type { PlayerLayout } from "../screenTokens";

interface Props {
  layout: PlayerLayout;
  title: string;
  line: string | null;
  onClose: () => void;
  /** iPhone couché : iOS y retire l'heure et la batterie, le lecteur les rend. */
  clock: boolean;
  /** Diffuser, image dans l'image. */
  children?: ReactNode;
}

/** Le haut du lecteur : fermer, ce qu'on regarde, où l'envoyer. */
export const TopBar = memo(function TopBar({ layout, title, line, onClose, clock, children }: Props) {
  const { t } = useTranslation("player");
  return (
    <View pointerEvents="box-none" style={[st.top, { paddingTop: layout.top, paddingLeft: layout.left - 12, paddingRight: layout.right - 8 }]}>
      <LinearGradient pointerEvents="none" colors={["rgba(0, 0, 0, 0.7)", "rgba(0, 0, 0, 0)"]} style={StyleSheet.absoluteFill} />
      <RoundButton icon="caret_down-bold" label={t("close")} kind="quiet" onPress={onClose} />
      <View pointerEvents="none" style={st.words}>
        <Title size={layout.pad ? "section" : "item"} lines={1}>{title}</Title>
        {line ? <Txt kind="note" tone="ink" lines={1} style={st.line}>{line}</Txt> : null}
      </View>
      {clock ? <View pointerEvents="none"><PlayerClock /></View> : null}
      {children}
    </View>
  );
});

const st = StyleSheet.create({
  top: { position: "absolute", left: 0, right: 0, top: 0, paddingBottom: 40, flexDirection: "row", alignItems: "center", gap: 6 },
  words: { flex: 1, paddingRight: 8 },
  line: { opacity: 0.75 },
});
