import { memo, useCallback, useMemo, useState } from "react";
import { FlatList, Keyboard, Pressable, StyleSheet, Text, TextInput, View, type LayoutChangeEvent } from "react-native";
import { useTranslation } from "react-i18next";
import { SendHorizontal } from "lucide-react-native";
import type { GifItem } from "@tentacle-tv/api-client";
import { WT_CHAT_MAX_LENGTH, WT_QUICK_REACTIONS, isWtAdminChatMessage, type WtChatMessageDto } from "@tentacle-tv/shared";
import { FONT_FAMILY, PLAYER, RADIUS } from "@/theme";
import { haptic } from "@/utils/haptics";
import { WtEmojiPicker } from "./WtEmojiPicker";
import { WtGifPicker } from "./WtGifPicker";


/** En dessous (téléphone couché, clavier ouvert), les réactions rapides s'effacent : le dernier message garde sa place. */
const TIGHT_H = 200;

/** Ce qui occupe le bas du panneau, sous le fil : réactions rapides, grille d'emojis ou GIF. */
type ChatTray = "quick" | "emoji" | "gif";

/**
 * Le chat du groupe, posé sur la vidéo — VRAIMENT interactif : on enchaîne
 * messages, réactions, emojis et GIF sans quitter le fil. Sous le fil, selon
 * le choix : les six réactions d'un toucher, la grille d'emojis du bureau
 * (`WtEmojiPicker`, qui reste ouverte pour une rafale) ou les GIF ; puis
 * « X est en train d'écrire… » et la saisie, toujours au-dessus du clavier (évité par le cadre : `WtPlayerFrame`).
 * Une seule vue pour la feuille du téléphone et la colonne de l'iPad ;
 * couleurs du lecteur (`PLAYER`). Pas d'écho local : un message s'affiche
 * quand le serveur le renvoie.
 */
export const WtChatPanel = memo(function WtChatPanel({ messages, selfId, onSend, onReact, onSendGif, typingText, onTyping }: {
  messages: readonly WtChatMessageDto[];
  selfId: string | null;
  /** Faux : le débit partagé a refusé l'envoi — le brouillon reste. */
  onSend: (text: string) => boolean;
  onReact: (emoji: string) => boolean;
  onSendGif: (gif: GifItem) => boolean;
  /** « X est en train d'écrire… », déjà dit en mots (null : personne). */
  typingText?: string | null;
  /** Une frappe : le crochet partagé en tire l'avis d'écriture (anti-rafale compris). */
  onTyping?: () => void;
}) {
  const { t } = useTranslation("watchTogether");
  const [draft, setDraft] = useState("");
  const [tray, setTray] = useState<ChatTray>("quick");
  const [tight, setTight] = useState(false);
  const measure = useCallback((e: LayoutChangeEvent) => setTight(e.nativeEvent.layout.height < TIGHT_H), []);
  // Liste inversée : le dernier message reste collé à la saisie.
  const reversed = useMemo(() => [...messages].reverse(), [messages]);

  const send = useCallback(() => {
    const text = draft.trim();
    if (!text) return;
    // Refusé par le débit partagé (rafale) : le brouillon reste, on réessaie.
    if (onSend(text.slice(0, WT_CHAT_MAX_LENGTH))) setDraft("");
  }, [draft, onSend]);

  const react = useCallback((emoji: string) => {
    if (onReact(emoji)) haptic("select");
  }, [onReact]);

  const type = useCallback((text: string) => {
    setDraft(text);
    if (text.trim() !== "") onTyping?.();
  }, [onTyping]);

  const toggle = (next: ChatTray) => () => {
    // Le clavier et le tiroir veulent la même place.
    Keyboard.dismiss();
    setTray((cur) => (cur === next ? "quick" : next));
  };

  return (
    <View style={st.panel} onLayout={measure} testID="wt-chat">
      <FlatList
        data={reversed}
        inverted
        keyExtractor={(m) => m.id}
        renderItem={({ item }) => <ChatLine message={item} self={!isWtAdminChatMessage(item) && item.userId === selfId} />}
        contentContainerStyle={st.list}
        keyboardShouldPersistTaps="handled"
        ListEmptyComponent={<Text style={st.empty}>{t("chatEmpty")}</Text>}
      />
      {tray === "quick" && !tight && (
        <View style={st.reactions}>
          {WT_QUICK_REACTIONS.map((emoji) => (
            <Pressable
              key={emoji}
              onPress={() => react(emoji)}
              accessibilityRole="button"
              accessibilityLabel={emoji}
              style={({ pressed }) => [st.reaction, pressed && st.reactionPressed]}
              testID={`wt-react-${emoji}`}
            >
              <Text style={st.reactionText}>{emoji}</Text>
            </Pressable>
          ))}
        </View>
      )}
      {tray === "emoji" && <WtEmojiPicker onPick={react} />}
      {tray === "gif" && (
        <View style={st.gifTray}>
          <WtGifPicker onSend={(gif) => { if (onSendGif(gif)) haptic("tap"); }} onClose={() => setTray("quick")} />
        </View>
      )}
      {typingText ? (
        <Text style={st.typing} numberOfLines={1} accessibilityLiveRegion="polite" testID="wt-chat-typing">{typingText}</Text>
      ) : null}
      <View style={st.inputRow}>
        <TrayToggle label="😀" a11y={t("pickerOpenEmojis")} active={tray === "emoji"} onPress={toggle("emoji")} testID="wt-chat-emoji" />
        <TrayToggle label="GIF" a11y={t("pickerOpenGifs")} active={tray === "gif"} onPress={toggle("gif")} testID="wt-chat-gif" />
        <TextInput
          value={draft}
          onChangeText={type}
          onFocus={() => setTray("quick")}
          placeholder={t("chatPlaceholder")}
          placeholderTextColor={PLAYER.textTertiary}
          maxLength={WT_CHAT_MAX_LENGTH}
          onSubmitEditing={send}
          returnKeyType="send"
          blurOnSubmit={false}
          // Android, téléphone couché : sans cela, le clavier ouvre sa propre page et cache toute la conversation.
          disableFullscreenUI
          style={st.input}
          accessibilityLabel={t("chatPlaceholder")}
          testID="wt-chat-input"
        />
        <Pressable
          onPress={send}
          disabled={draft.trim() === ""}
          accessibilityRole="button"
          accessibilityLabel={t("chatSend")}
          style={({ pressed }) => [st.send, draft.trim() === "" && st.sendDisabled, pressed && st.reactionPressed]}
          testID="wt-chat-send"
        >
          <SendHorizontal size={20} color={PLAYER.text} />
        </Pressable>
      </View>
    </View>
  );
});

function TrayToggle({ label, a11y, active, onPress, testID }: {
  label: string; a11y: string; active: boolean; onPress: () => void; testID: string;
}) {
  return (
    <Pressable onPress={onPress} accessibilityRole="button" accessibilityLabel={a11y} accessibilityState={{ expanded: active }}
      style={({ pressed }) => [st.toggle, active && st.toggleActive, pressed && st.reactionPressed]} testID={testID}>
      <Text style={st.toggleLabel}>{label}</Text>
    </Pressable>
  );
}

const ChatLine = memo(function ChatLine({ message, self }: { message: WtChatMessageDto; self: boolean }) {
  const { t } = useTranslation("watchTogether");
  // L'administration (tableau de bord des sessions) : une note sur toute la largeur, jamais « soi ».
  if (isWtAdminChatMessage(message)) {
    return (
      <View style={[st.line, st.lineAdmin]} accessibilityRole="text">
        <Text style={[st.author, st.authorAdmin]} numberOfLines={1}>{t("chatAdmin")}</Text>
        {message.header ? <Text style={[st.text, st.headerAdmin]}>{message.header}</Text> : null}
        <Text style={st.text}>{message.text}</Text>
      </View>
    );
  }
  return (
    <View style={[st.line, self && st.lineSelf]}>
      {!self && <Text style={st.author} numberOfLines={1}>{message.username}</Text>}
      <Text style={st.text}>{message.text}</Text>
    </View>
  );
});

const st = StyleSheet.create({
  panel: { flex: 1, minHeight: 0 },
  list: { paddingHorizontal: 12, paddingVertical: 8, gap: 6 },
  empty: { color: PLAYER.textTertiary, fontSize: 14, textAlign: "center", paddingVertical: 24, fontFamily: FONT_FAMILY.regular },
  line: {
    alignSelf: "flex-start", maxWidth: "85%", paddingHorizontal: 12, paddingVertical: 8,
    borderRadius: RADIUS.xl, backgroundColor: PLAYER.fillSoft,
  },
  lineSelf: { alignSelf: "flex-end", backgroundColor: PLAYER.accent },
  lineAdmin: { alignSelf: "stretch", maxWidth: "100%", borderWidth: StyleSheet.hairlineWidth, borderColor: PLAYER.accent },
  authorAdmin: { color: PLAYER.accent, textTransform: "uppercase", letterSpacing: 0.5 },
  headerAdmin: { fontFamily: FONT_FAMILY.semibold },
  author: { color: PLAYER.textTertiary, fontSize: 12, marginBottom: 2, fontFamily: FONT_FAMILY.semibold },
  text: { color: PLAYER.text, fontSize: 15, lineHeight: 20, fontFamily: FONT_FAMILY.regular },
  reactions: { flexDirection: "row", justifyContent: "space-between", paddingHorizontal: 8, paddingTop: 4 },
  reaction: { width: 44, height: 44, alignItems: "center", justifyContent: "center", borderRadius: 22 },
  reactionPressed: { opacity: 0.6, transform: [{ scale: 0.92 }] },
  reactionText: { fontSize: 24 },
  inputRow: { flexDirection: "row", alignItems: "center", gap: 6, padding: 8 },
  input: {
    flex: 1, minHeight: 44, paddingHorizontal: 14, borderRadius: RADIUS.pill, color: PLAYER.text, fontSize: 16,
    backgroundColor: PLAYER.fillSoft, fontFamily: FONT_FAMILY.regular,
  },
  send: { width: 44, height: 44, borderRadius: 22, alignItems: "center", justifyContent: "center", backgroundColor: PLAYER.accent },
  sendDisabled: { opacity: 0.4 },
  toggle: { width: 40, height: 44, borderRadius: 20, alignItems: "center", justifyContent: "center", backgroundColor: PLAYER.fillSoft },
  toggleActive: { backgroundColor: PLAYER.accent },
  toggleLabel: { color: PLAYER.text, fontSize: 13, fontFamily: FONT_FAMILY.bold },
  gifTray: { height: 300, flexShrink: 1, minHeight: 0, overflow: "hidden" },
  typing: { paddingHorizontal: 14, paddingTop: 4, color: PLAYER.textTertiary, fontSize: 13, fontStyle: "italic", fontFamily: FONT_FAMILY.regular },
});
