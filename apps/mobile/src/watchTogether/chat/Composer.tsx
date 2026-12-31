import { memo, useCallback, useEffect, useRef } from "react";
import { StyleSheet, TextInput, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { RoundButton, TYPE, useSettledColor, useSkin } from "@/kit";
import { askRoom } from "../session/roomDoor";
import { useRoomChat } from "../session/roomStore";
import { useDraft, writeDraft } from "./draftStore";

const AnimatedInput = Animated.createAnimatedComponent(TextInput);

/** Le temps que la feuille se pose : un clavier qui monte pendant qu'elle arrive la fait sauter. */
const SETTLED_MS = 360;

/** La saisie : on écrit, on envoie, le clavier reste pour la suite. `ready` : on est venu répondre, le clavier s'ouvre seul. */
export const Composer = memo(function Composer({ onSend, onFocus, ready }: { onSend: () => void; onFocus: () => void; ready?: boolean }) {
  const { t } = useTranslation("watchTogether");
  const { styles, mode } = useSkin();
  const grey = useSettledColor("ink3");
  const caret = useSettledColor("key");
  const draft = useDraft();
  const longest = useRoomChat()?.messageMax || undefined;
  const field = useRef<TextInput>(null);
  useEffect(() => {
    if (!ready) return undefined;
    const timer = setTimeout(() => field.current?.focus(), SETTLED_MS);
    return () => clearTimeout(timer);
  }, [ready]);
  const write = useCallback((text: string) => {
    writeDraft(text);
    if (text.trim()) void askRoom({ type: "chatTyping" });
  }, []);
  return (
    <View style={st.row}>
      <Animated.View style={[st.box, styles.fill.fill2]}>
        <AnimatedInput
          ref={field} value={draft} onChangeText={write} onFocus={onFocus} onSubmitEditing={onSend} submitBehavior="submit" returnKeyType="send"
          placeholder={t("chatPlaceholder")} placeholderTextColor={grey} selectionColor={caret} keyboardAppearance={mode} maxLength={longest}
          // Android, téléphone couché : sans cela, le clavier ouvre sa propre page et cache toute la conversation.
          disableFullscreenUI
          accessibilityLabel={t("chatPlaceholder")} maxFontSizeMultiplier={1.2} style={[TYPE.field, st.input, styles.text.ink]} testID="wt-chat-input"
        />
      </Animated.View>
      <RoundButton kind="action" icon="paper_plane_right-fill" label={t("chatSend")} disabled={draft.trim() === ""} onPress={onSend} testID="wt-chat-send" />
    </View>
  );
});

const st = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", gap: 10, paddingTop: 4 },
  box: { flex: 1, height: 50, borderRadius: 25, justifyContent: "center" },
  input: { height: 50, paddingHorizontal: 20, paddingVertical: 0 },
});
