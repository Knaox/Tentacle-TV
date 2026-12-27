import { memo, useCallback } from "react";
import { StyleSheet, TextInput, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { WT_CHAT_MAX_LENGTH } from "@tentacle-tv/shared";
import { RoundButton, TYPE, useSettledColor, useSkin } from "@/kit";
import { askRoom } from "../session/roomDoor";
import { useDraft, writeDraft } from "./draftStore";

const AnimatedInput = Animated.createAnimatedComponent(TextInput);

/** La saisie : on écrit, on envoie, le clavier reste pour la suite. */
export const Composer = memo(function Composer({ onSend, onFocus }: { onSend: () => void; onFocus: () => void }) {
  const { t } = useTranslation("watchTogether");
  const { styles, mode } = useSkin();
  const grey = useSettledColor("ink3");
  const caret = useSettledColor("key");
  const draft = useDraft();
  const write = useCallback((text: string) => {
    writeDraft(text);
    if (text.trim()) void askRoom({ type: "chatTyping" });
  }, []);
  return (
    <View style={st.row}>
      <Animated.View style={[st.box, styles.fill.fill2]}>
        <AnimatedInput
          value={draft} onChangeText={write} onFocus={onFocus} onSubmitEditing={onSend} submitBehavior="submit" returnKeyType="send"
          placeholder={t("chatPlaceholder")} placeholderTextColor={grey} selectionColor={caret} keyboardAppearance={mode} maxLength={WT_CHAT_MAX_LENGTH}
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
