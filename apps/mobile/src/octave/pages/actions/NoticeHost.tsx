/**
 * Octave mobile — l'AVIS d'un geste (« Ajouté à Soirée », « Annuler ») : une pilule de verre dans le couloir des avis de l'app, sous
 * l'en-tête, jamais sur une rangée, une poignée ni la barre. Seul son bouton prend le doigt ; le reste le laisse passer.
 */
import { StyleSheet, View } from "react-native";
import Animated, { FadeOutUp, Keyframe } from "react-native-reanimated";
import { Glass, Icon, SkinProvider, TextLink, Txt, useGutters } from "@/kit";
import { EASE, HARDLY, TIME } from "@/kit/motion";
import { useShellInsets, useToastTop } from "@/kit/shell";
import { dismissNotice, useNotice } from "../env/notices";

const ICON = { success: ["check-bold", "ok"], error: ["warning_circle-bold", "bad"], info: ["info-bold", "ink2"] } as const;
/** Jamais depuis zéro : le verre d'Apple ne paraît pas s'il naît sous une vue transparente. */
const ARRIVE = new Keyframe({
  from: { opacity: HARDLY, transform: [{ translateY: -20 }, { scale: 0.94 }] },
  to: { opacity: 1, transform: [{ translateY: 0 }, { scale: 1 }], easing: EASE },
}).duration(TIME.fold);

export function NoticeHost() {
  const notice = useNotice();
  const top = useToastTop();
  const { left } = useShellInsets();
  const { right } = useGutters();
  if (!notice) return null;
  const { action } = notice;
  const [icon, tone] = ICON[notice.kind === "success" || notice.kind === "error" ? notice.kind : "info"];
  return (
    <SkinProvider>
      <View pointerEvents="box-none" style={[st.lane, { top, left, paddingRight: right }]}>
        <Animated.View key={notice.id} pointerEvents="box-none" entering={ARRIVE} exiting={FadeOutUp.duration(TIME.exit)} style={st.pill} accessibilityLiveRegion="polite">
          <Glass radius={24} weight="bar" />
          <View pointerEvents="none" style={st.said}>
            <Icon name={icon} size={18} tone={tone} />
            <View style={st.words}>
              {notice.title ? <Txt kind="chip">{notice.title}</Txt> : null}
              <Txt kind={notice.title ? "cardNote" : "chip"} tone={notice.title ? "ink2" : "ink"} lines={2}>{notice.message}</Txt>
            </View>
          </View>
          {action ? <TextLink tone="key" onPress={() => { dismissNotice(); action.onPress(); }} style={st.act}>{action.label}</TextLink> : null}
        </Animated.View>
      </View>
    </SkinProvider>
  );
}

const st = StyleSheet.create({
  lane: { position: "absolute", right: 0, zIndex: 50, alignItems: "center", paddingLeft: 16 },
  pill: { flexDirection: "row", alignItems: "center", gap: 14, maxWidth: 480, minHeight: 48, paddingHorizontal: 18, paddingVertical: 10 },
  said: { flexShrink: 1, flexDirection: "row", alignItems: "center", gap: 11 },
  words: { flexShrink: 1 },
  act: { paddingLeft: 4 },
});
