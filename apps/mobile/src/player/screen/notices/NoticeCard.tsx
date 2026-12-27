import { memo, useEffect, useRef, useState } from "react";
import { AccessibilityInfo, StyleSheet, View } from "react-native";
import Animated, { FadeInUp, FadeOutUp } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Button, Icon, RoundButton, Txt, type IconName } from "@/kit";
import { useScreenReaderEnabled } from "@/hooks/useScreenReaderEnabled";
import { GRAPHITE_CARD } from "../screenTokens";

export interface PlayerNotice {
  /** Un autre avis, ou le même une autre fois : il reparaît et son temps repart. */
  key: string;
  icon: IconName;
  title: string;
  text?: string;
  action?: { label: string; run: () => void };
  /** Il s'en va seul au bout de ce temps ; `null` : il attend qu'on le ferme, ou que sa cause passe. */
  durationMs: number | null;
  /** Fermé, ou son temps écoulé. */
  onDone: () => void;
}

/**
 * Un avis du lecteur. Son temps s'arrête tant qu'un doigt est dessus, et ne court pas pour un lecteur d'écran. `low` : peu de
 * hauteur (téléphone couché) ; plus large, son geste sur la même ligne, il s'arrête au-dessus des boutons du milieu.
 */
export const NoticeCard = memo(function NoticeCard({ notice, low }: { notice: PlayerNotice; low: boolean }) {
  const { t } = useTranslation("notices");
  const { icon, title, text, action, durationMs } = notice;
  const spoken = useScreenReaderEnabled();
  const [held, setHeld] = useState(false);
  const done = useRef(notice.onDone);
  done.current = notice.onDone;
  useEffect(() => {
    if (durationMs === null || held || spoken) return;
    const timer = setTimeout(() => done.current(), durationMs);
    return () => clearTimeout(timer);
  }, [durationMs, held, spoken]);
  const said = [title, text].filter(Boolean).join(". ");
  useEffect(() => { AccessibilityInfo.announceForAccessibility(said); }, [said]);
  const act = action ? <Button size="small" onPress={action.run} style={low ? undefined : st.action}>{action.label}</Button> : null;
  return (
    <Animated.View
      entering={FadeInUp.duration(220)} exiting={FadeOutUp.duration(140)} style={[st.card, low && st.low]}
      onTouchStart={() => setHeld(true)} onTouchEnd={() => setHeld(false)} onTouchCancel={() => setHeld(false)}
    >
      <Icon name={icon} size={19} color="#ffffff" />
      <View accessible accessibilityRole="alert" accessibilityLabel={said} style={st.words}>
        <Txt kind="chip" color="#ffffff">{title}</Txt>
        {text ? <Txt kind="cardNote" color="rgba(255, 255, 255, 0.78)">{text}</Txt> : null}
        {low ? null : act}
      </View>
      {low ? act : null}
      <RoundButton icon="x-bold" label={t("close")} kind="quiet" size={44} onPress={notice.onDone} />
    </Animated.View>
  );
});

const st = StyleSheet.create({
  card: { flexDirection: "row", alignItems: "center", gap: 12, width: "100%", maxWidth: 460, minHeight: 56, paddingLeft: 16, paddingRight: 4, borderRadius: 20, backgroundColor: GRAPHITE_CARD },
  low: { maxWidth: 620 },
  words: { flex: 1, paddingVertical: 11, gap: 2 },
  action: { alignSelf: "flex-start", marginTop: 8 },
});
