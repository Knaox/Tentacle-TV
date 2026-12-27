import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon, Press, Txt, useSkin } from "@/kit";

export type ChatTray = "quick" | "emoji" | "gif";

interface Props {
  reactions: readonly string[];
  tray: ChatTray;
  onReact: (emoji: string) => void;
  onTray: (tray: ChatTray) => void;
}

/** Les réactions d'un appui, puis de quoi en choisir d'autres, et les GIF. Elles se partagent la largeur. */
export const QuickRow = memo(function QuickRow({ reactions, tray, onReact, onTray }: Props) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  return (
    <Animated.View style={st.row}>
      {reactions.map((emoji) => (
        <Press key={emoji} label={emoji} onPress={() => onReact(emoji)} scale={0.82} style={st.cell} testID={`wt-react-${emoji}`}>
          <Text allowFontScaling={false} style={st.emoji}>{emoji}</Text>
        </Press>
      ))}
      <Press label={t(tray === "emoji" ? "pickerClose" : "pickerOpenEmojis")} state={{ expanded: tray === "emoji" }} onPress={() => onTray("emoji")} style={st.cell} testID="wt-chat-emoji">
        <Icon name={tray === "emoji" ? "x-bold" : "smiley-regular"} size={tray === "emoji" ? 17 : 24} tone="ink2" />
      </Press>
      <Press label={t(tray === "gif" ? "pickerClose" : "pickerOpenGifs")} state={{ expanded: tray === "gif" }} onPress={() => onTray("gif")} style={st.gif} testID="wt-chat-gif">
        <Animated.View key={String(tray === "gif")} style={[st.pill, tray === "gif" ? styles.fill.ink : styles.fill.fill2]}>
          <Txt kind="buttonSmall" tone={tray === "gif" ? "bg" : "ink"} maxFontSizeMultiplier={1.1}>GIF</Txt>
        </Animated.View>
      </Press>
    </Animated.View>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", height: 48 },
  cell: { flex: 1, height: 44, alignItems: "center", justifyContent: "center" },
  emoji: { fontSize: 25, lineHeight: 32 },
  gif: { height: 44, paddingLeft: 6, justifyContent: "center" },
  pill: { height: 34, paddingHorizontal: 13, borderRadius: 17, justifyContent: "center" },
});
