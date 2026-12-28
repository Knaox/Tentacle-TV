import { memo, useCallback, useEffect, useRef, useState } from "react";
import { Keyboard, StyleSheet, View, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import { useTranslation } from "react-i18next";
import type { WtGifItem } from "@tentacle-tv/core/generated/WtGifItem";
import { Txt } from "@/kit";
import { haptic } from "@/utils/haptics";
import { askRoom } from "../session/roomDoor";
import { useRoomChat } from "../session/roomStore";
import { Composer } from "./Composer";
import { EmojiTray } from "./EmojiTray";
import { GifTray } from "./GifTray";
import { QuickRow, type ChatTray } from "./QuickRow";
import { ChatThread } from "./ChatThread";
import { readDraft, writeDraft } from "./draftStore";

/** « Doucement » : le temps de le lire. */
const SLOW_MS = 1_800;
/** En dessous (téléphone couché, clavier ouvert), les réactions s'effacent : le dernier message garde sa place. */
const TIGHT = 230;

/**
 * LE CHAT DU GROUPE, le même dans la salle, dans sa feuille et à côté du film : le fil, les réactions d'un appui, les emojis et
 * les GIF qui restent ouverts pour une rafale, la saisie. Tant qu'il est là, les messages sont lus. `sheet` : il vit dans une
 * feuille, qui prend le doigt quand le fil est en haut. `compose` : ouvert pour répondre, on peut écrire tout de suite.
 */
export const ChatPanel = memo(function ChatPanel({ sheet, compose, style }: { sheet?: boolean; compose?: boolean; style?: StyleProp<ViewStyle> }) {
  const { t } = useTranslation("watchTogether");
  const chat = useRoomChat();
  const [tray, setTray] = useState<ChatTray>("quick");
  const [slow, setSlow] = useState(false);
  const [tight, setTight] = useState(false);
  const measure = useCallback((event: LayoutChangeEvent) => setTight(event.nativeEvent.layout.height < TIGHT), []);

  useEffect(() => {
    void askRoom({ type: "chatSetOpen", open: true });
    return () => { void askRoom({ type: "chatSetOpen", open: false }); };
  }, []);

  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  useEffect(() => () => clearTimeout(timer.current), []);
  const slowDown = useCallback(() => {
    setSlow(true);
    clearTimeout(timer.current);
    timer.current = setTimeout(() => setSlow(false), SLOW_MS);
  }, []);

  const send = useCallback(async () => {
    const text = readDraft();
    if (!text.trim()) return;
    // Vidé tout de suite : on enchaîne. Refusé par le débit, il revient, sauf si l'on a déjà écrit autre chose.
    writeDraft("");
    const reply = await askRoom({ type: "chatSend", text });
    if (reply.ok && reply.data) return;
    if (!readDraft()) writeDraft(text);
    slowDown();
  }, [slowDown]);
  const react = useCallback((emoji: string) => {
    haptic("select");
    void askRoom({ type: "chatReaction", emoji }).then((reply) => { if (reply.ok && !reply.data) slowDown(); });
  }, [slowDown]);
  const sendGif = useCallback(({ url, w, h }: WtGifItem) => {
    haptic("tap");
    void askRoom({ type: "chatGif", gif: { url, w, h } }).then((reply) => { if (reply.ok && !reply.data) slowDown(); });
  }, [slowDown]);
  const pick = useCallback((next: ChatTray) => {
    // Le clavier et le tiroir veulent la même place.
    if (next !== "quick") Keyboard.dismiss();
    setTray((was) => (was === next ? "quick" : next));
  }, []);
  const onFocus = useCallback(() => setTray("quick"), []);

  const typing = chat?.typing ? t(chat.typing.key, chat.typing.params) : null;
  const line = slow ? t("chatSlowDown") : chat && chat.held > 0 ? t("chatHeld", { count: chat.held }) : typing;
  return (
    <View style={[st.panel, style]} onLayout={measure} testID="wt-chat">
      <ChatThread chat={chat} sheet={sheet} />
      {/* Sa place est toujours tenue : qui écrit ne fait pas sauter le fil. */}
      <Txt kind="cardNote" tone="ink3" lines={1} accessibilityLiveRegion="polite" style={st.line}>{line ?? " "}</Txt>
      {tray === "emoji" ? <EmojiTray onPick={react} /> : tray === "gif" ? <GifTray onPick={sendGif} /> : null}
      {tight && tray === "quick" ? null : <QuickRow reactions={chat?.quickReactions ?? []} tray={tray} onReact={react} onTray={pick} />}
      <Composer onSend={send} onFocus={onFocus} ready={compose} />
    </View>
  );
});

const st = StyleSheet.create({
  panel: { flex: 1, minHeight: 0 },
  line: { marginTop: 6 },
});
