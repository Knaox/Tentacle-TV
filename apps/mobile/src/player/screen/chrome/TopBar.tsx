import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { LinearGradient } from "expo-linear-gradient";
import { useTranslation } from "react-i18next";
import { RoundButton, Txt } from "@/kit";
import { PlayerClock } from "../../chrome/PlayerClock";
import type { PlayerLayout } from "../screenTokens";
import { TitleMark } from "./TitleMark";

interface Props {
  layout: PlayerLayout;
  title: string;
  logo?: string | null;
  line: string | null;
  onClose: () => void;
  /** iPhone couché : iOS y retire l'heure et la batterie, le lecteur les rend. */
  clock: boolean;
  /** Diffuser, image dans l'image. */
  children?: ReactNode;
}

/** Le haut du lecteur : fermer, ce qu'on regarde, où l'envoyer. */
export const TopBar = memo(function TopBar({ layout, title, logo, line, onClose, clock, children }: Props) {
  const { t } = useTranslation("player");
  return (
    <View pointerEvents="box-none" style={[st.top, { paddingTop: layout.top, paddingLeft: layout.left - 12, paddingRight: layout.right - 8 }]}>
      <LinearGradient pointerEvents="none" colors={["rgba(0, 0, 0, 0.7)", "rgba(0, 0, 0, 0)"]} style={StyleSheet.absoluteFill} />
      <RoundButton icon="caret_down-bold" label={t("close")} kind="quiet" onPress={onClose} />
      <View pointerEvents="none" style={st.words}>
        <TitleMark title={title} logo={logo} size={layout.pad ? "section" : "item"} height={layout.pad ? 46 : layout.land ? 34 : 30} max={layout.pad ? 280 : 190} />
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
