import { memo, useEffect } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { runOnJS, useAnimatedReaction } from "react-native-reanimated";
import { useIsFocused } from "@react-navigation/native";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import type { WtHomeStripKind } from "@tentacle-tv/core/generated/WtHomeStripKind";
import { Button, CountBadge, Gutter, Icon, Press, RoundButton, Txt, useKitSize, useSkin } from "@/kit";
import { useWatchedPage } from "@/kit/shell/pageUnder";
import { useSay } from "@/utils/said";
import { setDoorCarried } from "../away/doorStore";
import { enterRoom } from "../session/enterRoom";
import { askAffinity, askRoom, doInRoom } from "../session/roomDoor";
import { openAffinityPage, openHall } from "../session/roomPaths";
import { setRoomSheet } from "../session/roomSheets";
import { useRoomAround, useRoomChat, useRoomSession } from "../session/roomStore";

interface Gestures {
  act: () => void;
  /** Toucher la ligne ailleurs que son bouton. */
  open?: () => void;
  dismiss?: () => void;
}

/** Laquelle se montre et ce qu'elle dit, c'est au moteur (`watch_together/around/strip.rs`) ; où elle mène, à l'app. */
const GESTURES: Readonly<Record<WtHomeStripKind, Gestures>> = {
  affinity: { act: openAffinityPage, dismiss: () => void askAffinity({ type: "pillDismiss" }) },
  playing: { act: () => void doInRoom({ type: "sessionJoinPlayback" }), open: openHall },
  group: { act: openHall },
  invites: { act: () => setRoomSheet("inbox") },
  elsewhere: { act: () => void enterRoom({ type: "sessionJoinHere" }, "elsewhereJoinFailed"), dismiss: () => void askRoom({ type: "aroundElsewhereHide" }) },
};

/** La soirée, à l'accueil : une ligne et son geste. Rien quand il n'y a ni groupe, ni invitation. */
export const WtHomeStrip = memo(function WtHomeStrip() {
  const { t } = useTranslation("watchTogether");
  const { say } = useSay();
  const { styles } = useSkin();
  const session = useRoomSession();
  const strip = useRoomAround()?.strip ?? null;
  const talks = useCoreFeature("watchTogether.chat") && session?.isInGroup === true;
  const unread = useRoomChat()?.unread ?? 0;
  useCarriesDoor(talks);
  if (!strip) return null;
  const { kind } = strip;
  const text = say(strip.text);
  const { act, open = act, dismiss } = GESTURES[kind];
  return (
    <Gutter style={st.wrap}>
      <View style={st.strip} testID={`wt-home-${kind}`}>
        <Animated.View style={[StyleSheet.absoluteFill, st.plate, styles.fill.bg1]} />
        <Press label={text} onPress={open} scale={0.985} style={st.main}>
          <Icon name="users_three-regular" size={22} tone="key" />
          <Txt kind="row" lines={2} style={st.text}>{text}</Txt>
        </Press>
        {talks ? (
          <View>
            <RoundButton size={36} icon="chat_circle_text-regular" label={unread > 0 ? t("chatUnreadAria", { count: unread }) : t("chatOpenAria")} onPress={() => setRoomSheet("chat")} testID="wt-home-chat" />
            {unread > 0 ? <View pointerEvents="none" style={st.count}><CountBadge count={unread} /></View> : null}
          </View>
        ) : null}
        <Button size="small" onPress={act} testID="wt-home-action">{say(strip.action)}</Button>
        {strip.dismissible && dismiss ? <Press label={t("affinityDismiss")} onPress={dismiss} style={st.dismiss}><Icon name="x-bold" size={14} tone="ink3" /></Press> : null}
      </View>
    </Gutter>
  );
});

/** Descendue de tant, la page a emmené la ligne : la pastille flottante reprend sa place. */
const LEFT_BEHIND = 80;

/** Au téléphone, la ligne tient lieu de pastille du chat tant que l'accueil est en haut (`away/doorStore`). */
function useCarriesDoor(talks: boolean): void {
  const { pad } = useKitSize();
  const { scrollY } = useWatchedPage();
  const focused = useIsFocused();
  const on = talks && focused && !pad;
  useAnimatedReaction(() => on && scrollY.value < LEFT_BEHIND, (now, was) => { if (now !== was) runOnJS(setDoorCarried)(now); }, [on, scrollY]);
  useEffect(() => () => setDoorCarried(false), []);
}

const st = StyleSheet.create({
  count: { position: "absolute", top: -5, right: -5 },
  wrap: { paddingTop: 14 },
  strip: { flexDirection: "row", alignItems: "center", minHeight: 60, maxWidth: 640, paddingLeft: 18, paddingRight: 12, gap: 8 },
  plate: { borderRadius: 22, borderCurve: "continuous" },
  main: { flex: 1, minHeight: 60, flexDirection: "row", alignItems: "center", gap: 14 },
  text: { flex: 1 },
  dismiss: { width: 36, height: 44, alignItems: "center", justifyContent: "center" },
});
