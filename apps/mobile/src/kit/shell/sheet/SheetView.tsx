/**
 * Une feuille : elle monte d'un ressort, suit le doigt, se lance. Le doigt la prend n'importe où, tant que
 * ce qu'elle fait défiler est en haut. Le voile et Retour la referment. En mouvement réduit, elle fond.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { BackHandler, Pressable, StyleSheet, View, type LayoutChangeEvent } from "react-native";
import { useTranslation } from "react-i18next";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { LinearTransition, runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { clamp, EASE, fadeTo, HARDLY, releaseVelocity, springTo, surfaceMoves, TIME, useCalm } from "../../motion";
import { SHEET_SHADOW, GutterProvider, useSkin } from "../../theme";
import { MorphGlass } from "../MorphGlass";
import { SheetScrollContext } from "./SheetScroll";
import { SHEET_GUTTER, sheetCloses, sheetFrame, sheetTravel, type SheetRoom } from "./sheetGeometry";
import { removeSheet, type SheetPlacement, type SheetSpec } from "./sheetStore";

const FAR = 4000;
/** Le haut de la feuille : par sa poignée, elle se pousse même quand son contenu a défilé. */
const HANDLE_ZONE = 34;
/** La part du voile : sous un verre, une page trop noircie n'a plus rien à lui donner. */
const DIM = 0.7;
/** Son contenu change de taille : elle et son verre suivent ensemble. */
const GROW = LinearTransition.duration(TIME.fade).easing(EASE);

export function SheetView({ sheet, placement, pad, room }: { sheet: SheetSpec; placement: SheetPlacement; pad: boolean; room: SheetRoom }) {
  const { styles, mode } = useSkin();
  const { t } = useTranslation("common");
  const calm = useCalm();
  const { id, visible } = sheet;
  const frame = sheetFrame(placement, pad, room);
  const side = frame.shape === "side";

  const [size, setSize] = useState(0);
  const travel = sheetTravel(frame, size, room);
  const at = useSharedValue(FAR);
  // Le verre d'Apple né sous une vue tout à fait transparente ne paraît jamais.
  const fade = useSharedValue(HARDLY);
  const course = useSharedValue(travel);
  const scrollTop = useSharedValue(0);

  const gone = useCallback(() => removeSheet(id), [id]);
  const onClose = useRef(sheet.onClose);
  onClose.current = sheet.onClose;
  const askClose = useCallback(() => onClose.current(), []);

  useEffect(() => { course.value = travel; }, [course, travel]);

  // Elle part dès que sa taille est connue ; refermée, elle repart d'où elle est.
  const measured = size > 0;
  const placed = useRef(false);
  useEffect(() => {
    if (!measured) return;
    if (visible) surfaceMoves();
    const done = (finished?: boolean) => {
      "worklet";
      if (finished) runOnJS(gone)();
    };
    if (calm) {
      at.value = 0;
      fade.value = fadeTo(visible ? 1 : 0, TIME.fade, visible ? undefined : done);
      return;
    }
    fade.value = 1;
    if (visible) {
      if (!placed.current) at.value = travel;
      placed.current = true;
      at.value = springTo(0, "sheet", { precision: 0.3 });
    } else at.value = springTo(travel, "sheetClose", { precision: 0.5, onDone: done });
    // La course change avec le contenu : la feuille posée n'a pas à repartir.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [visible, measured, calm]);

  useEffect(() => {
    if (!visible) return undefined;
    const sub = BackHandler.addEventListener("hardwareBackPress", () => { askClose(); return true; });
    return () => sub.remove();
  }, [visible, askClose]);

  const from = useSharedValue({ x: 0, y: 0, decided: false, handle: false });
  const start = useSharedValue(0);
  const trip = useSharedValue({ downAt: 0, movedAt: 0 });
  const drag = useMemo(() => Gesture.Pan()
    .enabled(visible)
    .manualActivation(true)
    .maxPointers(1)
    .onTouchesDown((event) => {
      const touch = event.allTouches[0];
      from.value = { x: touch?.absoluteX ?? 0, y: touch?.absoluteY ?? 0, decided: false, handle: (touch?.y ?? HANDLE_ZONE) < HANDLE_ZONE };
      trip.value = { downAt: Date.now(), movedAt: Date.now() };
    })
    .onTouchesMove((event, manager) => {
      const touch = event.allTouches[0];
      if (from.value.decided || !touch) return;
      const dx = touch.absoluteX - from.value.x;
      const dy = touch.absoluteY - from.value.y;
      if (Math.hypot(dx, dy) < 5) return;
      from.value = { ...from.value, decided: true };
      const along = side ? dx : dy;
      const across = side ? dy : dx;
      const takes = along > 0 && Math.abs(along) > Math.abs(across) && (side || from.value.handle || scrollTop.value <= 0);
      if (takes) manager.activate();
      else manager.fail();
    })
    .onStart(() => { start.value = at.value; })
    .onUpdate((event) => {
      at.value = Math.max(0, start.value + (side ? event.translationX : event.translationY));
      trip.value = { downAt: trip.value.downAt, movedAt: Date.now() };
    })
    .onEnd((event, success) => {
      const travelled = side ? event.absoluteX - from.value.x : event.absoluteY - from.value.y;
      const velocity = releaseVelocity(side ? event.velocityX : event.velocityY, travelled, trip.value, Date.now());
      if (success && sheetCloses(at.value, velocity, course.value)) runOnJS(askClose)();
      at.value = success && sheetCloses(at.value, velocity, course.value)
        ? springTo(course.value, "sheetClose", { velocity, precision: 0.5, onDone: (finished) => { if (finished) runOnJS(gone)(); } })
        : springTo(0, "settle", { velocity, precision: 0.3 });
    }), [visible, side, askClose, gone, at, course, from, start, trip, scrollTop]);

  const scrim = useAnimatedStyle(() => ({ opacity: DIM * fade.value * clamp(1 - at.value / Math.max(1, course.value)) }));
  const move = useAnimatedStyle(() => ({
    opacity: fade.value,
    transform: [{ translateX: side ? at.value : 0 }, { translateY: side ? 0 : at.value }],
  }), [side]);

  const { shape, radius, maxHeight, spare = 0, ...position } = frame;
  const foot = shape === "bottom" && room.keyboard === 0 ? Math.max(0, room.safeBottom - 14) : 0;
  const scroll = useMemo(() => ({ scrollTop, drag, foot }), [scrollTop, drag, foot]);
  const onLayout = (e: LayoutChangeEvent) => setSize(Math.round(e.nativeEvent.layout.height));
  const gutter = pad && !side ? 26 : SHEET_GUTTER;
  const free = room.height - room.keyboard;

  return (
    <View style={StyleSheet.absoluteFill} pointerEvents={visible ? "auto" : "none"} accessibilityViewIsModal onAccessibilityEscape={askClose}>
      <Animated.View style={[StyleSheet.absoluteFill, scrim, styles.fill.scrim]}>
        <Pressable style={StyleSheet.absoluteFill} onPress={askClose} accessibilityRole="button" accessibilityLabel={t("close")} />
      </Animated.View>
      <View pointerEvents="box-none" style={[st.stage, shape === "card" && st.center, { height: free }]}>
        {/* Deux vues : le doigt et le ressort déplacent la première, un contenu qui change de taille la seconde. La première a
            une hauteur FIXE et la tient par le bas (ou le centre) : à la taille de son contenu, elle sautait avec lui, et la
            feuille se décollait du bord le temps que la seconde la rattrape. */}
        <Animated.View pointerEvents="box-none" style={[shape === "card" ? [st.center, { width: position.width, height: free }] : [st.edge, position, shape === "bottom" && st.bottom], move]}>
          <GestureDetector gesture={drag}>
            <Animated.View
              onLayout={onLayout}
              layout={GROW}
              accessibilityLabel={sheet.label}
              style={[
                { maxHeight, borderRadius: radius },
                side && st.tall, shape === "card" && st.wide, st.sheet, { boxShadow: SHEET_SHADOW[mode] },
              ]}
            >
              <MorphGlass radius={radius} weight="sheet" layout={GROW} />
              {side ? null : <Animated.View style={[st.handle, styles.fill.fill2]} />}
              <GutterProvider left={gutter} right={gutter + spare} room={position.width ?? room.width - 16}>
                <SheetScrollContext.Provider value={scroll}>{sheet.content}</SheetScrollContext.Provider>
              </GutterProvider>
            </Animated.View>
          </GestureDetector>
        </Animated.View>
      </View>
    </View>
  );
}

const st = StyleSheet.create({
  stage: { position: "absolute", left: 0, right: 0, top: 0 },
  center: { alignItems: "center", justifyContent: "center" },
  edge: { position: "absolute" },
  // Au-dessus de son contenu, elle laisse passer le doigt : le voile s'y touche.
  bottom: { bottom: 8, top: 0, justifyContent: "flex-end" },
  wide: { alignSelf: "stretch" },
  tall: { flex: 1 },
  sheet: { overflow: "hidden" },
  handle: { width: 38, height: 5, borderRadius: 3, alignSelf: "center", marginTop: 9 },
});
