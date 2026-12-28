import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, View, type LayoutChangeEvent } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { Gesture, GestureDetector, ScrollView } from "react-native-gesture-handler";
import { runOnJS } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import type { WtPlace } from "@tentacle-tv/core/generated/WtPlace";
import { Button, Face, Lines, RoundButton, Row, Segmented, Txt, useSkin } from "@/kit";
import { springTo } from "@/kit/motion";
import { useKeyboardUp } from "@/kit/shell/keyboard";
import { ChatPanel } from "../chat/ChatPanel";
import { LeaveSheet } from "../hall/LeaveSheet";
import { PlaceSheet } from "../hall/PlaceSheet";
import { placeWords } from "../hall/Seat";
import { setRoomSheet } from "../session/roomSheets";
import { useRoomSession } from "../session/roomStore";
import type { GroupPanelLayout } from "./groupPanelLayout";
import type { RoomChrome } from "./useRoomChrome";

export type RoomTab = "people" | "chat";

interface Props {
  chrome: RoomChrome;
  layout: GroupPanelLayout;
  edges: { top: number; right: number; bottom: number };
}

/** Poussé de tant, ou lancé, il se referme. */
const AWAY = 90;
const FLING = 700;
/** En dessous, l'en-tête s'efface pour la conversation. */
const TIGHT = 230;

/** LE PANNEAU DU GROUPE pendant un film : la conversation, et qui est là. Du graphite, comme tout ce qui touche une image. */
export const RoomPanel = memo(function RoomPanel({ chrome, layout, edges }: Props) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const hasChat = useCoreFeature("watchTogether.chat");
  const { close, setTab } = chrome;
  const tab = hasChat ? chrome.tab : "people";
  const below = layout === "below";
  // Téléphone couché, clavier ouvert : il reste la hauteur d'un message. L'en-tête la lui laisse, et revient avec le clavier baissé.
  const [tight, setTight] = useState(false);
  const measure = useCallback((event: LayoutChangeEvent) => setTight(event.nativeEvent.layout.height < TIGHT), []);
  // Android ne dit pas toujours la dernière hauteur quand le clavier et la rotation se croisent : couché, le clavier suffit à le savoir.
  const typing = useKeyboardUp();
  const bare = tab === "chat" && (tight || (typing && layout === "over"));

  // Sa poignée le renvoie d'où il vient : vers le bas sous le film, vers la droite à côté.
  const at = useSharedValue(below ? 60 : 40);
  const light = useSharedValue(0);
  useMemo(() => { at.value = springTo(0, "sheet", { precision: 0.3 }); light.value = springTo(1, "sheet", { precision: 0.01 }); }, [at, light]);
  const drag = useMemo(() => Gesture.Pan()
    .activeOffsetY(below ? [-9999, 8] : [-9999, 9999]).activeOffsetX(below ? [-9999, 9999] : [-9999, 8])
    .onUpdate((event) => { at.value = Math.max(0, below ? event.translationY : event.translationX); })
    .onEnd((event) => {
      const speed = below ? event.velocityY : event.velocityX;
      if (at.value > AWAY || speed > FLING) runOnJS(close)();
      at.value = springTo(0, "settle", { velocity: speed, precision: 0.3 });
    }), [below, at, close]);
  const move = useAnimatedStyle(() => ({ opacity: light.value, transform: [below ? { translateY: at.value } : { translateX: at.value }] }), [below]);

  const frame = below ? [st.below, { paddingBottom: Math.max(10, edges.bottom) }]
    : [layout === "over" ? st.over : st.side, { paddingRight: edges.right + 14, paddingTop: Math.max(12, edges.top), paddingBottom: Math.max(10, edges.bottom) }];
  return (
    <Animated.View style={[st.panel, frame, move, styles.fill.bg1]} onLayout={measure} testID="wt-group-panel">
      <GestureDetector gesture={drag}>
        <View style={bare && st.folded}>
          {below ? <Animated.View style={[st.handle, styles.fill.fill2]} /> : null}
          <View style={st.head}>
            {hasChat ? (
              <Segmented options={[{ key: "chat", label: t("chatTitle") }, { key: "people", label: t("yourGroup") }]} value={tab} onChange={setTab} label={t("yourGroup")} style={st.tabs} />
            ) : <Txt kind="strong" style={st.tabs}>{t("yourGroup")}</Txt>}
            <RoundButton icon="x-bold" size={40} label={t("close")} onPress={close} />
          </View>
        </View>
      </GestureDetector>
      {tab === "chat" ? <ChatPanel /> : <People onClose={close} />}
    </Animated.View>
  );
});

/** Qui est là, ce que fait chacun ; inviter, rendre une place, partir. */
function People({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation("watchTogether");
  const session = useRoomSession();
  const [held, setHeld] = useState<WtPlace | null>(null);
  const [leaving, setLeaving] = useState(false);
  return (
    <>
      <ScrollView style={st.people} showsVerticalScrollIndicator={false}>
        <Lines>
          {(session?.places ?? []).map((place) => (
            <Row
              key={place.userId} title={place.isSelf ? t("you") : place.name} note={placeWords(place, t)} plain
              left={<Face picture={place.face.photo} name={place.name} size={40} />} onPress={place.canKick ? () => setHeld(place) : undefined} hint={place.canKick ? t("kick") : undefined}
            />
          ))}
        </Lines>
      </ScrollView>
      <View style={st.acts}>
        {session?.mayInvite ? <Button icon="user_plus-regular" onPress={() => setRoomSheet("invite")} style={st.grow} testID="wt-invite">{t("invite")}</Button> : null}
        <Button icon="sign_out-regular" onPress={() => setLeaving(true)} style={st.grow} testID="wt-leave">{t("hallLeave")}</Button>
      </View>
      <PlaceSheet place={held} onClose={() => setHeld(null)} />
      <LeaveSheet visible={leaving} onClose={() => setLeaving(false)} onLeft={onClose} />
    </>
  );
}

const st = StyleSheet.create({
  panel: { flex: 1, minHeight: 0, paddingHorizontal: 16, borderCurve: "continuous", overflow: "hidden" },
  below: { borderTopLeftRadius: 28, borderTopRightRadius: 28 },
  side: { borderTopLeftRadius: 28, borderBottomLeftRadius: 28 },
  over: { borderTopLeftRadius: 28, borderBottomLeftRadius: 28 },
  handle: { width: 38, height: 5, borderRadius: 3, alignSelf: "center", marginTop: 9 },
  head: { flexDirection: "row", alignItems: "center", gap: 12, height: 56 },
  folded: { display: "none" },
  tabs: { flex: 1 },
  people: { flex: 1, minHeight: 0 },
  acts: { flexDirection: "row", gap: 10, paddingTop: 10 },
  grow: { flex: 1 },
});
