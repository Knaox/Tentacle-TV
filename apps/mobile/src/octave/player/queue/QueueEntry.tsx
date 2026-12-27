/**
 * Une entrée de la file : un appui la lit, la poignée la range, glissée vers la gauche elle s'en va, un appui long offre les
 * deux derniers gestes à qui ne glisse pas. Un titre illisible reste là, pâli : la lecture le saute.
 */
import { memo, useCallback, useContext, useMemo, type ReactElement } from "react";
import { StyleSheet, View } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { OctaveQueueRow } from "@tentacle-tv/core/generated/octave/OctaveQueueRow";
import { Icon, Picture, Press, Txt } from "@/kit";
import { useSwipeRow } from "@/kit/motion";
import { SheetScrollContext } from "@/kit/shell/sheet/SheetScroll";
import type { ReorderSlot } from "../../reorder/ReorderList";
import { music } from "../music";
import { useCover } from "../useCover";

export const ENTRY_HEIGHT = 62;
/** Ce qu'une ligne garde de chaque côté : tenue, elle grandit un peu, et la liste rognerait sa pochette. */
export const ENTRY_INSET = 10;

interface QueueEntryProps {
  entry: OctaveQueueRow;
  slot: ReorderSlot;
  onHold: (entry: OctaveQueueRow) => void;
  /** Le balayage a pris la ligne, puis l'a rendue. */
  onSwipe: (held: boolean) => void;
}

export const QueueEntry = memo(function QueueEntry({ entry, slot, onHold, onSwipe }: QueueEntryProps) {
  const { t } = useTranslation("music");
  const { uid, title, artist, unavailable } = entry;
  const cover = useCover(entry.artwork, entry.artworkUrl);
  const remove = useCallback(() => music.remove(uid), [uid]);
  const { gesture, style, rightStyle } = useSwipeRow({ onLeft: remove, removesLeft: true, enabled: !slot.lifted, onHold: onSwipe });
  const note = unavailable ? [artist, t("unplayableTrack.badge")].filter(Boolean).join(" · ") : artist;
  return (
    <View style={st.row}>
      <GestureDetector gesture={gesture}>
        <Animated.View style={[st.content, style]}>
          <Press
            label={t("track.play", { title: [title, note].filter(Boolean).join(", ") })} holdLabel={t("listening.more")} scale={0.985}
            onPress={() => music.jumpTo(uid)} onLongPress={() => onHold(entry)} style={[st.open, unavailable && st.pale]}
          >
            <View style={st.cover}><Picture source={cover} shape="square" radius={9} icon="music_notes-regular" /></View>
            <View style={st.words}>
              <Txt kind="row" lines={1}>{title}</Txt>
              <Txt kind="cardNote" tone="ink2" lines={1}>{note}</Txt>
            </View>
          </Press>
          {slot.handle ? <Handle title={title} slot={slot} /> : null}
          {/* Le rouge suit la ligne, collé à son bord : la page ne se voit jamais au travers. */}
          <Animated.View pointerEvents="none" style={[st.away, rightStyle]}><Icon name="trash-regular" size={22} color="#ffffff" /></Animated.View>
        </Animated.View>
      </GestureDetector>
    </View>
  );
});

/** « La liste a défilé » d'un rien : la feuille laisse le doigt. */
const HELD = 0.5;

/** Dans une feuille, un doigt posé sur la poignée range la file : il ne tire pas la feuille, même en haut de la liste. */
function Handle({ title, slot }: { title: string; slot: ReorderSlot }) {
  const top = useContext(SheetScrollContext)?.scrollTop ?? null;
  const grip = <Grip title={title} slot={slot} />;
  return top ? <Held top={top}>{grip}</Held> : grip;
}

function Held({ top, children }: { top: SharedValue<number>; children: ReactElement }) {
  const guard = useMemo(() => {
    const free = () => {
      "worklet";
      if (top.value === HELD) top.value = 0;
    };
    return Gesture.Manual()
      .onTouchesDown(() => { if (top.value <= 0) top.value = HELD; })
      .onTouchesUp(free)
      .onTouchesCancelled(free);
  }, [top]);
  return <GestureDetector gesture={guard}><View collapsable={false}>{children}</View></GestureDetector>;
}

function Grip({ title, slot }: { title: string; slot: ReorderSlot }) {
  const { t } = useTranslation("music");
  return (
    <View
      {...slot.handle}
      accessible accessibilityRole="adjustable" accessibilityLabel={t("listOrder.handle", { title })}
      accessibilityActions={[{ name: "increment", label: t("queue.moveUp") }, { name: "decrement", label: t("queue.moveDown") }]}
      onAccessibilityAction={(event) => slot.onStep(event.nativeEvent.actionName === "increment" ? -1 : 1)}
      style={st.handle}
    >
      <Icon name="dots_six_vertical-regular" size={21} tone={slot.lifted ? "key" : "ink3"} />
    </View>
  );
}

const st = StyleSheet.create({
  row: { height: ENTRY_HEIGHT, paddingHorizontal: ENTRY_INSET, overflow: "hidden" },
  content: { height: ENTRY_HEIGHT, flexDirection: "row", alignItems: "center" },
  open: { flex: 1, height: ENTRY_HEIGHT, flexDirection: "row", alignItems: "center", gap: 13 },
  pale: { opacity: 0.5 },
  cover: { width: 46 },
  words: { flex: 1, minWidth: 0 },
  handle: { width: 48, height: ENTRY_HEIGHT, alignItems: "flex-end", justifyContent: "center" },
  away: { position: "absolute", left: "100%", top: 0, bottom: 0, width: "100%", justifyContent: "center", paddingLeft: 26, marginLeft: 8, backgroundColor: "#c3203c" },
});
