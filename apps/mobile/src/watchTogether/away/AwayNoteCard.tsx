import { memo, useEffect } from "react";
import { AccessibilityInfo, StyleSheet, Text, View } from "react-native";
import { Image } from "expo-image";
import Animated, { FadeIn, FadeOut, Keyframe } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Face, Glass, Icon, Press, Tag, Txt, useKitSize, useSkin } from "@/kit";
import { EASE, TIME, useCalm } from "@/kit/motion";
import { useToastTop } from "@/kit/shell/ToastLane";
import { useToast } from "@/kit/shell/toastStore";
import { useShellInsets } from "@/kit/shell/useShellInsets";
import { useSwipeDismiss } from "@/notices/useSwipeDismiss";
import { useFaceOf } from "../session/useFaceOf";
import type { WtAwayNote } from "@tentacle-tv/core/generated/WtAwayNote";

/** Un avis bref de l'app occupe la même place : le message se pose dessous. */
const TOAST = 56;

const ARRIVE = new Keyframe({
  from: { opacity: 0, transform: [{ translateY: -26 }, { scale: 0.94 }] },
  to: { opacity: 1, transform: [{ translateY: 0 }, { scale: 1 }], easing: EASE },
}).duration(TIME.fold);
const LEAVE = new Keyframe({
  from: { opacity: 1, transform: [{ translateY: 0 }, { scale: 1 }] },
  to: { opacity: 0, transform: [{ translateY: -18 }, { scale: 0.97 }], easing: EASE },
}).duration(TIME.exit);

interface AwayNoteCardProps {
  note: WtAwayNote;
  /** Combien d'autres messages sont rangés dessous. */
  under: number;
  onOpen: () => void;
  onDismiss: () => void;
}

/** Un message du groupe, en passant : un appui y répond, un doigt vers le haut ou de côté l'écarte. */
export const AwayNoteCard = memo(function AwayNoteCard({ note, under, onOpen, onDismiss }: AwayNoteCardProps) {
  const { t } = useTranslation("watchTogether");
  const { styles } = useSkin();
  const { pad } = useKitSize();
  const calm = useCalm();
  const top = useToastTop() + (useToast() ? TOAST : 0);
  // Sur tablette, au milieu de la page, à côté de la colonne : là où passent les autres avis.
  const { left } = useShellInsets();
  const { panHandlers, style } = useSwipeDismiss(onDismiss);
  const face = useFaceOf(note.userId);
  const name = note.admin ? t("chatAdmin") : note.name;
  const said = note.text ?? (note.gif ? "GIF" : [note.emoji, note.times > 1 ? `×${note.times}` : null].filter(Boolean).join(" "));
  useEffect(() => { AccessibilityInfo.announceForAccessibility(`${name}, ${said}`); }, [note.key]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <View pointerEvents="box-none" style={[st.lane, { top, left }]}>
      <Animated.View
        entering={calm ? FadeIn.duration(TIME.fade) : ARRIVE} exiting={calm ? FadeOut.duration(TIME.fade) : LEAVE}
        style={[st.width, { maxWidth: pad ? 460 : 420 }]}
      >
        <Animated.View style={style} {...panHandlers}>
          {/* D'autres dessous : on en voit le bord, le compte dit combien. */}
          {under > 0 ? <Animated.View style={[st.under, styles.fill.glassSolid]} /> : null}
          <Press
            label={`${name}, ${said}`} hint={t("chatOpenAria")} onPress={onOpen} scale={0.98} style={st.card} testID="wt-away-note"
          >
            <Glass radius={26} weight="bar" />
            {/* Il se pose sur une page pleine de mots : sans cette couche, on lisait les siens et ceux d'en dessous. */}
            <Animated.View style={[StyleSheet.absoluteFill, st.ground, styles.fill.glassSolid]} />
            {note.admin ? <View style={st.bell}><Icon name="bell-regular" size={20} tone="key" /></View> : <Face picture={face} name={note.name} size={38} />}
            <Animated.View key={note.key} entering={FadeIn.duration(TIME.fade)} style={st.said}>
              <View style={st.words}>
                <Txt kind="cardNote" tone="ink2" lines={1}>{name}</Txt>
                {note.text ? <Txt kind="row" lines={2}>{note.text}</Txt> : note.gif ? <Txt kind="row" lines={1}>GIF</Txt> : (
                  <View style={st.reaction}>
                    <Text allowFontScaling={false} style={st.emoji}>{note.emoji}</Text>
                    {note.times > 1 ? <Txt kind="strong" tone="ink2" num>{`×${note.times}`}</Txt> : null}
                  </View>
                )}
              </View>
              {note.gif ? <Image source={{ uri: note.gif.url }} style={st.gif} contentFit="cover" accessible={false} /> : null}
            </Animated.View>
            {under > 0 ? <Tag tone="key">{`+${under}`}</Tag> : null}
            <Icon name="chat_circle_text-regular" size={20} tone="ink3" />
          </Press>
        </Animated.View>
      </Animated.View>
    </View>
  );
});

const st = StyleSheet.create({
  lane: { position: "absolute", right: 0, alignItems: "center", paddingHorizontal: 14 },
  width: { width: "100%" },
  card: { flexDirection: "row", alignItems: "center", gap: 12, minHeight: 64, paddingLeft: 13, paddingRight: 16, paddingVertical: 10 },
  ground: { borderRadius: 26, opacity: 0.95 },
  under: { position: "absolute", left: 16, right: 16, bottom: -6, height: 40, borderRadius: 22, opacity: 0.72 },
  bell: { width: 38, height: 38, alignItems: "center", justifyContent: "center" },
  said: { flex: 1, minWidth: 0, flexDirection: "row", alignItems: "center", gap: 10 },
  words: { flex: 1, minWidth: 0, gap: 1 },
  reaction: { flexDirection: "row", alignItems: "center", gap: 6 },
  emoji: { fontSize: 26, lineHeight: 34 },
  gif: { width: 72, height: 52, borderRadius: 12 },
});
