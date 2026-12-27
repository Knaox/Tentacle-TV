/**
 * Un menu à l'écran : le verre du bouton devient le menu, puis redevient le bouton. UN rectangle passe de l'un à l'autre
 * (`LinearTransition`, le moyen de la barre) : le verre reste entier, bords compris, ce qu'une échelle déformerait. Ses lignes
 * tiennent au coin d'où il part, et paraissent en route. En mouvement réduit, il fond sur place.
 */
import { useCallback, useEffect, useRef, useState, type RefObject } from "react";
import { BackHandler, Pressable, ScrollView, StyleSheet, View, type LayoutChangeEvent } from "react-native";
import { useTranslation } from "react-i18next";
import Animated, { LinearTransition, runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { clamp, fadeTo, HARDLY, springPhysics, SPRINGS, springTo, surfaceMoves, type SpringName, TIME, useCalm } from "../../motion";
import { measureOnStage } from "../../navigation/stageFrame";
import type { Rect } from "../../navigation/zoomGeometry";
import { FLOAT_SHADOW, NoGutters, useSkin } from "../../theme";
import { MorphGlass } from "../MorphGlass";
import type { SheetRoom } from "../sheet/sheetGeometry";
import { removeSheet, type SheetSpec } from "../sheet/sheetStore";
import { MENU, menuBox } from "./menuGeometry";

/** Le même ressort que `springTo` : le rectangle et ce qui paraît dedans arrivent ensemble. */
const riding = (name: SpringName) => {
  const { stiffness, damping } = springPhysics(SPRINGS[name]);
  return LinearTransition.springify().mass(1).stiffness(stiffness).damping(damping);
};
const GROW = riding("menu");
const BACK = riding("sheetClose");
/** Rentré à ce peu près, il s'en va : son verre couvrait l'icône du bouton jusqu'au dernier frisson du ressort. */
const HOME = 0.06;

const place = ({ x, y, w, h }: Rect) => ({ left: x, top: y, width: w, height: h });

export function MenuView({ sheet: { id, visible, label, onClose, content }, anchor, room }: { sheet: SheetSpec; anchor: RefObject<View | null>; room: SheetRoom }) {
  const { mode } = useSkin();
  const { t } = useTranslation("common");
  const calm = useCalm();
  const [from] = useState<Rect>(() => measureOnStage(anchor.current) ?? { x: room.width / 2, y: room.safeTop, w: 0, h: 0 });
  const [tall, setTall] = useState(0);
  const box = menuBox(from, tall, room);
  const known = tall > 0;
  const open = visible && known;
  const ride = visible ? GROW : BACK;

  const shown = useSharedValue(0);
  const gone = useCallback(() => removeSheet(id), [id]);
  useEffect(() => {
    if (!known) return;
    if (visible) surfaceMoves();
    const done = visible ? undefined : (finished?: boolean) => {
      "worklet";
      if (finished) runOnJS(gone)();
    };
    shown.value = calm ? fadeTo(visible ? 1 : 0, TIME.fade, done) : springTo(visible ? 1 : 0, visible ? "menu" : "sheetClose", { precision: visible ? 0.004 : HOME, onDone: done });
  }, [visible, known, calm, shown, gone]);

  const askClose = useRef(onClose);
  askClose.current = onClose;
  const close = useCallback(() => askClose.current(), []);
  useEffect(() => {
    if (!visible) return undefined;
    const sub = BackHandler.addEventListener("hardwareBackPress", () => { close(); return true; });
    return () => sub.remove();
  }, [visible, close]);

  // Les lignes attendent que le verre leur ait fait de la place ; en rentrant, elles s'effacent les premières.
  const lines = useAnimatedStyle(() => ({ opacity: calm ? 1 : clamp((shown.value - 0.35) / 0.5) }), [calm]);
  // Immobile, il ne peut que fondre ; jamais à zéro, le verre d'Apple n'y renaîtrait pas.
  const whole = useAnimatedStyle(() => ({ opacity: calm ? Math.max(HARDLY, shown.value) : 1 }), [calm]);
  const measure = (event: LayoutChangeEvent) => setTall(Math.round(event.nativeEvent.layout.height));

  return (
    <View style={StyleSheet.absoluteFill} pointerEvents={visible ? "auto" : "none"} accessibilityViewIsModal onAccessibilityEscape={close}>
      <Pressable style={StyleSheet.absoluteFill} onPress={close} accessibilityRole="button" accessibilityLabel={t("close")} />
      <Animated.View style={[StyleSheet.absoluteFill, whole]} pointerEvents="box-none">
        <Animated.View layout={calm ? undefined : ride} style={[st.panel, { boxShadow: FLOAT_SHADOW[mode] }, place(open || calm ? box : from)]}>
          <MorphGlass radius={MENU.radius} weight="menu" layout={ride} />
          <Animated.View layout={calm ? undefined : ride} style={[StyleSheet.absoluteFill, st.clip]}>
            <Animated.View style={[{ width: box.w, height: known ? box.h : undefined }, lines]} accessibilityRole="menu" accessibilityLabel={label}>
              <ScrollView scrollEnabled={box.scrolls} bounces={false} showsVerticalScrollIndicator={false}>
                <View onLayout={measure} style={st.rows}><NoGutters>{content}</NoGutters></View>
              </ScrollView>
            </Animated.View>
          </Animated.View>
        </Animated.View>
      </Animated.View>
    </View>
  );
}

const st = StyleSheet.create({
  panel: { position: "absolute", borderRadius: MENU.radius },
  clip: { overflow: "hidden", borderRadius: MENU.radius },
  rows: { paddingVertical: 8 },
});
