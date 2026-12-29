import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Face, Spinner, Txt } from "@/kit";
import { GRAPHITE_CARD, type PlayerLayout } from "@/player/screen/screenTokens";
import { useSay } from "@/utils/said";
import { ReactionBubbles } from "../chat/ReactionBubbles";
import { useFaceOf } from "../session/useFaceOf";
import { useRoomAround, useRoomChat, useRoomSession } from "../session/roomStore";
import type { RoomChrome } from "./useRoomChrome";

/**
 * CE QUE LA SOIRÉE POSE SUR L'IMAGE : qui l'on attend, les réactions, ce qui vient de se passer, les messages reçus quand la
 * conversation n'est pas ouverte. Le doigt passe au travers.
 */
export const RoomLayers = memo(function RoomLayers({ chrome, layout, controls }: { chrome: RoomChrome; layout: PlayerLayout; controls: boolean }) {
  const { t } = useTranslation("watchTogether");
  const session = useRoomSession();
  const chat = useRoomChat();
  const notices = useRoomAround()?.notices ?? [];
  const { say } = useSay();
  if (!chrome.active) return null;
  const reading = chrome.open && chrome.tab === "chat";
  const waiting = session?.waiting ?? null;
  const messages = reading ? [] : chat?.toasts ?? [];
  const typing = !reading && chat?.typing ? t(chat.typing.key, chat.typing.params) : null;
  const foot = controls && !chrome.open ? layout.footTop + 12 : layout.bottom + 18;
  return (
    <>
      <ReactionBubbles bottom={foot} right={layout.right} />
      {waiting ? (
        <View pointerEvents="none" style={[st.waiting, { top: layout.headBottom }]}>
          <View style={st.chip} accessibilityLiveRegion="polite" testID="wt-waiting"><Spinner size={16} /><Txt kind="chip" lines={1}>{t(waiting.key, waiting.params)}</Txt></View>
        </View>
      ) : null}
      {notices.length + messages.length > 0 || typing ? (
        <View pointerEvents="none" style={[st.notes, { left: layout.left, bottom: foot }]}>
          {notices.map((notice) => <View key={`n${notice.id}`} style={st.note} accessibilityLiveRegion="polite"><Txt kind="note" tone={notice.tone === "error" ? "bad" : "ink"} lines={2}>{say(notice.text)}</Txt></View>)}
          {messages.map(({ id, userId, username, text, from, header }) => (
            <Preview key={id} userId={userId} name={from === "admin" ? t("chatAdmin") : username} text={header ? `${header} — ${text}` : text} />
          ))}
          {typing ? <View style={st.note}><Txt kind="cardNote" tone="ink2" lines={1}>{typing}</Txt></View> : null}
        </View>
      ) : null}
    </>
  );
});

/** Un message reçu, en passant : son visage, son nom, deux lignes. */
function Preview({ userId, name, text }: { userId: string; name: string; text: string }) {
  const face = useFaceOf(userId);
  return (
    <View style={[st.note, st.message]} accessible accessibilityLiveRegion="polite" accessibilityLabel={`${name}, ${text}`}>
      <Face picture={face} name={name} size={28} />
      <View style={st.words}><Txt kind="cardNote" tone="ink2" lines={1}>{name}</Txt><Txt kind="note" lines={2}>{text}</Txt></View>
    </View>
  );
}

const st = StyleSheet.create({
  waiting: { position: "absolute", left: 16, right: 16, alignItems: "center" },
  chip: { flexDirection: "row", alignItems: "center", gap: 10, maxWidth: "100%", height: 38, paddingHorizontal: 16, borderRadius: 19, backgroundColor: GRAPHITE_CARD },
  notes: { position: "absolute", gap: 8, maxWidth: 320, alignItems: "flex-start" },
  note: { paddingHorizontal: 14, paddingVertical: 9, borderRadius: 18, backgroundColor: GRAPHITE_CARD },
  message: { flexDirection: "row", alignItems: "center", gap: 10, paddingLeft: 10 },
  words: { flexShrink: 1 },
});
