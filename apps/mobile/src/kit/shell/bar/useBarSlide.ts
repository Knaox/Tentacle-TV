/**
 * LA BARRE SOUS LE DOIGT : on glisse d'un onglet à l'autre sans lever le pouce. La bulle suit le doigt, un petit choc à chaque onglet,
 * la page dessous change dès qu'il s'y arrête, et le relâché valide. Un appui simple reste un appui simple : rien ne se prend sous
 * huit points de course.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Gesture } from "react-native-gesture-handler";
import { runOnJS, useSharedValue, type SharedValue } from "react-native-reanimated";
import { haptic } from "@/utils/haptics";
import { springTo } from "../../motion";
import { middleOf, tabUnder, type Box } from "../barGeometry";
import type { ShellTab } from "../shellTypes";

const START = 8;
/** Le doigt marque un temps sur l'onglet : sa page se montre. Traversé d'un trait, il ne monte rien. */
const DWELL_MS = 110;
/** La page tarde à dire qu'elle est là : la bulle du doigt rend la main à celle de la barre quand même. */
const LATE_MS = 700;

interface BarSlideOptions {
  tabs: readonly ShellTab[];
  boxes: readonly Box[];
  active: string;
  enabled: boolean;
}

export interface BarSlide {
  gesture: ReturnType<typeof Gesture.Pan>;
  /** Le milieu de la bulle, et si elle est tenue (0 à 1). */
  at: SharedValue<number>;
  held: SharedValue<number>;
  lane: SharedValue<Box[]>;
  /** L'onglet sous la bulle ; `null` : rien ne glisse. */
  over: number | null;
}

export function useBarSlide({ tabs, boxes, active, enabled }: BarSlideOptions): BarSlide {
  const at = useSharedValue(0);
  const held = useSharedValue(0);
  const under = useSharedValue(-1);
  const home = useSharedValue(0);
  const lane = useSharedValue<Box[]>([]);
  const [over, setOver] = useState<number | null>(null);

  const latest = useRef({ tabs, active });
  latest.current = { tabs, active };
  const timer = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const goal = useRef<number | null>(null);
  const settled = useRef(false);

  const shape = JSON.stringify(boxes);
  useEffect(() => { lane.value = JSON.parse(shape) as Box[]; }, [lane, shape]);
  const lit = Math.max(0, tabs.findIndex(({ key }) => key === active));
  useEffect(() => { home.value = lit; }, [home, lit]);

  const wait = useCallback((run: () => void, ms: number) => {
    clearTimeout(timer.current);
    timer.current = setTimeout(run, ms);
  }, []);
  useEffect(() => () => clearTimeout(timer.current), []);

  /** Aller à cet onglet, s'il n'est pas déjà là. `passing` : on ne fait que passer, ce qui s'ouvre par-dessus attend le relâché. */
  const visit = useCallback((index: number, passing: boolean) => {
    const { tabs: list, active: now } = latest.current;
    const tab = list[index];
    if (!tab || tab.key === now || (passing && tab.opens)) return;
    tab.onPress();
  }, []);
  const cross = useCallback((index: number) => {
    goal.current = null;
    haptic("select");
    setOver(index);
    wait(() => visit(index, true), DWELL_MS);
  }, [visit, wait]);
  const finish = useCallback(() => {
    clearTimeout(timer.current);
    goal.current = null;
    setOver(null);
  }, []);
  const maybeFinish = useCallback(() => {
    const target = goal.current;
    if (target === null || !settled.current) return;
    const { tabs: list, active: now } = latest.current;
    if (list[target]?.key === now || list[target]?.opens) finish();
    else wait(finish, LATE_MS);
  }, [finish, wait]);
  const choose = useCallback((index: number) => {
    clearTimeout(timer.current);
    goal.current = index;
    settled.current = false;
    setOver(index);
    visit(index, false);
  }, [visit]);
  const posed = useCallback(() => {
    settled.current = true;
    maybeFinish();
  }, [maybeFinish]);
  // La page est là, la bulle aussi : celle de la barre reprend sa place, au même endroit.
  useEffect(() => { maybeFinish(); }, [active, maybeFinish]);

  const gesture = useMemo(() => Gesture.Pan()
    .enabled(enabled)
    .maxPointers(1)
    .activeOffsetX([-START, START])
    .onStart((event) => {
      at.value = middleOf(lane.value, home.value);
      held.value = springTo(1, "settle");
      under.value = tabUnder(event.x, lane.value);
      runOnJS(cross)(under.value);
    })
    .onUpdate((event) => {
      const last = lane.value.length - 1;
      at.value = springTo(Math.min(middleOf(lane.value, last), Math.max(middleOf(lane.value, 0), event.x)), "finger", { precision: 0.3 });
      const next = tabUnder(event.x, lane.value);
      if (next === under.value) return;
      under.value = next;
      runOnJS(cross)(next);
    })
    .onEnd((_event, success) => {
      // Le système a repris le doigt (un appel, un geste du bord) : on reste où l'on en était.
      const target = success ? under.value : home.value;
      held.value = springTo(0, "settle");
      runOnJS(choose)(target);
      at.value = springTo(middleOf(lane.value, target), "settle", {
        precision: 0.3,
        onDone: () => {
          "worklet";
          runOnJS(posed)();
        },
      });
    }), [enabled, at, held, under, home, lane, cross, choose, posed]);

  return { gesture, at, held, lane, over };
}
