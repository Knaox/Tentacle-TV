import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { WtThreadRow } from "@tentacle-tv/core/generated/WtThreadRow";
import { ActionGradient, Face, Txt, useSkin } from "@/kit";
import { useFaceOf } from "../session/useFaceOf";

const FACE = 30;

/** Un message. Le premier d'une suite porte le visage et le nom ; des emojis seuls se montrent en grand, sans bulle. */
export const ChatLine = memo(function ChatLine({ row }: { row: WtThreadRow }) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const { message, isSelf, isAdmin, first, last, emojiOnly } = row;
  const face = useFaceOf(message.userId);
  // L'administration (tableau de bord des sessions) : une note sur toute la largeur, jamais un membre.
  if (isAdmin) {
    return (
      <Animated.View accessible style={[st.admin, styles.fill.soft]}>
        <Txt kind="caption" tone="key">{t("chatAdmin")}</Txt>
        {message.header ? <Txt kind="strong">{message.header}</Txt> : null}
        <Txt>{message.text}</Txt>
      </Animated.View>
    );
  }
  const words = emojiOnly
    ? <Text allowFontScaling={false} style={st.big}>{message.text}</Text>
    : <Txt tone={isSelf ? "onAction" : "ink"} style={st.text}>{message.text}</Txt>;
  return (
    <View accessible accessibilityLabel={`${isSelf ? t("you") : message.username}, ${message.text}`} style={[st.line, first && st.first, isSelf && st.mine]}>
      {isSelf ? null : <View style={st.face}>{last ? <Face picture={face} name={message.username} size={FACE} /> : null}</View>}
      <View style={[st.column, isSelf && st.columnMine]}>
        {first && !isSelf ? <Txt kind="cardNote" tone="ink3" lines={1} style={st.name}>{message.username}</Txt> : null}
        {emojiOnly ? words : isSelf ? (
          <View style={[st.bubble, last && st.tailMine]}><ActionGradient />{words}</View>
        ) : (
          <Animated.View style={[st.bubble, last && st.tail, styles.fill.bg2]}>{words}</Animated.View>
        )}
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "flex-end", gap: 8, marginTop: 3 },
  first: { marginTop: 10 },
  mine: { justifyContent: "flex-end" },
  face: { width: FACE, height: FACE },
  column: { flexShrink: 1, maxWidth: "80%", alignItems: "flex-start" },
  columnMine: { alignItems: "flex-end" },
  name: { marginLeft: 14, marginBottom: 3 },
  bubble: { paddingHorizontal: 15, paddingVertical: 9, borderRadius: 20, overflow: "hidden", borderCurve: "continuous" },
  tail: { borderBottomLeftRadius: 7 },
  tailMine: { borderBottomRightRadius: 7 },
  text: { fontSize: 15.5, lineHeight: 21 },
  big: { fontSize: 38, lineHeight: 48 },
  admin: { marginTop: 10, padding: 14, borderRadius: 18, gap: 3 },
});
