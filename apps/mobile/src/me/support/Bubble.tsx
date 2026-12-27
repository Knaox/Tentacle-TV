import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { isForeignMessage } from "@tentacle-tv/shared";
import type { TicketMessage } from "@tentacle-tv/core/generated/TicketMessage";
import { ActionGradient, Icon, Txt, useSkin } from "@/kit";
import { SelectableText } from "./SelectableText";

/** Un message du fil : les miens à droite, à la couleur de l'app ; ceux des autres à gauche, sous leur nom. */
export const Bubble = memo(function Bubble({ message, mine, when }: { message: TicketMessage; mine: boolean; when: string }) {
  const { t, i18n } = useTranslation("tickets");
  const { styles } = useSkin();
  const author = [message.username, message.isAdmin ? t("adminBadge") : null].filter(Boolean).join(", ");
  return (
    <View style={[st.block, mine ? st.mine : st.theirs]}>
      {mine ? null : <Txt kind="cardNote" tone="ink3">{author}</Txt>}
      <View style={st.bubble}>
        {mine ? <ActionGradient style={st.round} /> : <Animated.View style={[StyleSheet.absoluteFill, st.round, styles.fill.bg2]} />}
        <SelectableText tone={mine ? "onAction" : "ink"}>{message.body}</SelectableText>
      </View>
      <Txt kind="cardNote" tone="ink3">{when}</Txt>
      {isForeignMessage(message.body, i18n.language) ? (
        <View style={st.foreign}>
          <Icon name="translate-regular" size={13} tone="ink3" />
          <Txt kind="cardNote" tone="ink3" style={st.hint}>{t("translateHint")}</Txt>
        </View>
      ) : null}
    </View>
  );
});

const st = StyleSheet.create({
  block: { maxWidth: "84%", gap: 4 },
  mine: { alignSelf: "flex-end", alignItems: "flex-end" },
  theirs: { alignSelf: "flex-start", alignItems: "flex-start" },
  bubble: { paddingHorizontal: 15, paddingVertical: 10 },
  round: { borderRadius: 20 },
  foreign: { flexDirection: "row", gap: 6 },
  hint: { flexShrink: 1 },
});
