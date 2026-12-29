import { memo, useCallback, useEffect, useRef, type ReactNode } from "react";
import { AccessibilityInfo, Platform, StyleSheet, View } from "react-native";
import Animated, { FadeInUp, FadeOutUp, LinearTransition } from "react-native-reanimated";
import { FullWindowOverlay } from "react-native-screens";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import type { ShownAdminMessage } from "@tentacle-tv/core/generated/ShownAdminMessage";
import { SHEET_MAX_WIDTH, spacing } from "@/theme";
import { tellAdminMessage, useAdminMessages } from "./adminMessages";
import { MessageBanner } from "./MessageBanner";
import { useMessageCountdown } from "./useMessageCountdown";
import { haptic } from "@/utils/haptics";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";

/**
 * Les messages que l'administrateur envoie à cet appareil — depuis le tableau
 * de bord de Jellyfin (`DisplayMessage`) ou celui de Tentacle, web comme
 * mobile. Monté une fois, à la racine : ils arrivent aussi en pleine lecture.
 *
 * Sur iOS, le lecteur est une modale plein écran NATIVE, au-dessus de toute la
 * hiérarchie React de la racine : le bandeau passe par une `FullWindowOverlay`
 * (react-native-screens), posée seulement quand un message est là — elle ne
 * laisse passer aucun geste de plus que la place des bandeaux. Sur Android,
 * la modale vit dans la même fenêtre : une vue posée après la pile suffit.
 *
 * Combien, combien de temps, ce qui le suspend : le moteur le tient
 * (`adminMessages.ts`), le même que sur le bureau. Ici, un message temporaire
 * le DIT — compte à rebours et barre qui se vide.
 */

export function SessionMessageHost() {
  const { t } = useTranslation("sessions");
  const insets = useSafeAreaInsets();
  const { shown: messages, at } = useAdminMessages();

  // Un message arrive : le téléphone le fait sentir, et le lecteur d'écran le dit. Une fois.
  const seen = useRef(0);
  useEffect(() => {
    for (const message of messages) {
      if (message.id <= seen.current) continue;
      seen.current = message.id;
      haptic("notice");
      AccessibilityInfo.announceForAccessibility([t("messageFrom"), message.header, message.text].filter(Boolean).join(". "));
    }
  }, [messages, t]);

  useReportStartupOverlay("messages", messages.length > 0 ? "active" : "quiet");

  if (messages.length === 0) return null;

  const stack = (
    <View pointerEvents="box-none" style={[st.stack, { top: Math.max(insets.top, 12) + spacing.sm }]}>
      {messages.map((message) => (
        <Banner key={message.id} message={message} at={at} />
      ))}
    </View>
  );
  return <Overlay>{stack}</Overlay>;
}

/** Au-dessus de tout : la fenêtre entière sur iOS, la racine ailleurs. */
function Overlay({ children }: { children: ReactNode }) {
  if (Platform.OS === "ios") return <FullWindowOverlay>{children}</FullWindowOverlay>;
  return <View pointerEvents="box-none" style={[StyleSheet.absoluteFill, st.androidLayer]}>{children}</View>;
}

const Banner = memo(function Banner({ message, at }: { message: ShownAdminMessage; at: number }) {
  const { id } = message;
  const countdown = useMessageCountdown(message, at);
  const hold = useCallback((held: boolean) => tellAdminMessage({ type: "adminMessageHold", id, held }), [id]);
  const close = useCallback(() => tellAdminMessage({ type: "adminMessageClose", id }), [id]);
  return (
    <Animated.View
      entering={FadeInUp.duration(220)}
      exiting={FadeOutUp.duration(140)}
      layout={LinearTransition.duration(200)}
      style={st.item}
    >
      <MessageBanner
        header={message.header}
        text={message.text}
        countdown={countdown}
        durationMs={message.durationMs}
        onHold={hold}
        onDismiss={close}
      />
    </Animated.View>
  );
});

const st = StyleSheet.create({
  stack: {
    position: "absolute",
    left: spacing.md,
    right: spacing.md,
    alignItems: "center",
    gap: spacing.sm,
  },
  item: { width: "100%", maxWidth: SHEET_MAX_WIDTH },
  androidLayer: { zIndex: 100, elevation: 24 },
});
