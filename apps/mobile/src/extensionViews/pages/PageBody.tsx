/**
 * LA PAGE D'UNE EXTENSION : sa vue dessinée comme une page de l'app. Une image en tête, elle prend tout le haut et la page
 * suit en nappe ; sinon la page commence sous l'en-tête. Elle porte les couleurs de ce qu'elle met en avant.
 */
import { memo, useCallback, useEffect, useMemo, useRef, useState, type ReactNode, type RefObject } from "react";
import { StyleSheet, View } from "react-native";
import { scrollTo, runOnUI, useReducedMotion } from "react-native-reanimated";
import { Bone, GiantTitle, Gutter, PageBelow, Txt, WaitingRail, useKitSize, type SkinFace } from "@/kit";
import { ScreenScroll, useScreenScroll } from "@/kit/navigation";
import { PageRefresh } from "@/kit/navigation/PageRefresh";
import { useShellInsets } from "@/kit/shell";
import { HEADER } from "@/kit/shell/headerSize";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { DayJumpProvider, type DayJump } from "../calendar/jump";
import { ActionButtons } from "../nodes/ActionButton";
import { Blocks } from "../nodes/Nodes";
import type { PagePlan } from "../nodes/plan";
import type { ViewDocument } from "../types";
import { HOLD } from "../view/held";
import { ScrollStepsProvider, useScrollSteps } from "../view/scrollSteps";
import { SlidesScene } from "./ViewScene";

interface PageBodyProps {
  doc: ViewDocument;
  plan: PagePlan;
  onRefresh: () => Promise<void>;
  onFace: (face: SkinFace) => void;
  /** La scène d'une fiche, à la place du carrousel. */
  scene?: ReactNode;
  /** Au-dessus du premier bloc : les pages d'une extension qui en a plusieurs, les gestes d'une fiche. */
  lead?: ReactNode;
  /** La page dit son nom : aucune rubrique ne le fait pour elle. */
  named?: boolean;
}

const WIDTH = { narrow: 640, medium: 900, wide: undefined } as const;

export const PageBody = memo(function PageBody({ doc, plan, onRefresh, onFace, scene, lead, named }: PageBodyProps) {
  const { pad } = useKitSize();
  const { steps, scrolled } = useScrollSteps();
  const onScrollY = useCallback((y: number) => { "worklet"; scrolled.value = y; }, [scrolled]);
  const scroll = useScreenScroll({ onScrollY });
  const jump = useJump(scroll, pad && plan.tabs !== null ? HEADER.height + HEADER.foot : 0);
  const pull = usePullToRefresh(onRefresh);
  const slides = plan.scene?.node.kind === "carousel" ? plan.scene.node : null;
  const pictured = scene !== undefined || slides !== null;
  // Un autre onglet de la page : elle repart d'en haut, sans glisser sous les yeux.
  const tab = plan.tabs?.selected ?? null;
  const was = useRef(tab);
  const { ref } = scroll;
  useEffect(() => {
    if (was.current === tab) return;
    was.current = tab;
    runOnUI(() => { "worklet"; scrollTo(ref, 0, 0, false); })();
  }, [tab, ref]);
  // Sur tablette, l'en-tête d'ordinaire est dans la colonne : une page à rubriques en a un à elle, sous lequel elle commence.
  const barred = pad && plan.tabs !== null && !pictured;
  const room = WIDTH[doc.width ?? "wide"];
  const content = (
    <Gutter style={[pictured ? st.below : st.top, barred && st.barred, pad && room ? { maxWidth: room, width: "100%", alignSelf: "center" } : null]}>
      {named && !pictured ? (
        <View style={st.head}>
          <GiantTitle size="page" max={pad ? 92 : 66}>{doc.title}</GiantTitle>
          {doc.subtitle ? <Txt tone="ink2" style={st.subtitle}>{doc.subtitle}</Txt> : null}
        </View>
      ) : null}
      {doc.toolbar.length > 0 ? <ActionButtons actions={doc.toolbar} at="bar" lead style={st.toolbar} /> : null}
      {lead}
      <Blocks blocks={plan.blocks} />
    </Gutter>
  );
  return (
    <View style={st.fill} {...HOLD}>
      <ScrollStepsProvider value={steps}>
        <DayJumpProvider value={jump}>
          <ScreenScroll scroll={scroll} belowHeader={!pictured} refreshControl={<PageRefresh scene={pictured} refreshing={pull.refreshing} onRefresh={pull.onRefresh} />}>
            {scene ?? (slides && plan.scene ? <SlidesScene node={slides} at={plan.scene.at} onFace={onFace} /> : null)}
            {pictured ? <PageBelow>{content}</PageBelow> : content}
          </ScreenScroll>
        </DayJumpProvider>
      </ScrollStepsProvider>
    </View>
  );
});

/** Mener la page à un jour du calendrier : sous l'en-tête, sans le coller. */
function useJump(scroll: ReturnType<typeof useScreenScroll>, head: number): DayJump {
  const places = useRef(new Map<string, RefObject<View | null>>());
  const still = useReducedMotion();
  const { top } = useShellInsets();
  const { ref, scrollY } = scroll;
  return useMemo<DayJump>(() => ({
    put: (date, place) => { places.current.set(date, place); return () => { places.current.delete(date); }; },
    to: (date) => places.current.get(date)?.current?.measureInWindow((_x, y) => {
      runOnUI((target: number, glide: boolean) => { "worklet"; scrollTo(ref, 0, Math.max(0, scrollY.value + target), glide); })(y - top - head - 14, !still);
    }),
  }), [ref, scrollY, top, head, still]);
}

/** La page avant sa première vue : ses places, pas un vide. */
export function PageWaiting({ pictured }: { pictured?: boolean }) {
  const { pad } = useKitSize();
  const card = pad ? 150 : 122;
  const [late, setLate] = useState(false);
  // Une vue qui arrive tout de suite ne fait pas clignoter une silhouette.
  useEffect(() => { const timer = setTimeout(() => setLate(true), 150); return () => clearTimeout(timer); }, []);
  if (!late) return <View style={st.fill} />;
  return (
    <ScreenScroll belowHeader={!pictured}>
      <Gutter style={st.waiting}>
        <Bone height={pad ? 260 : 200} radius={24} />
        <Bone width={150} height={24} radius={8} rank={1} />
        <WaitingRail width={card} height={card * 1.5} />
        <Bone width={150} height={24} radius={8} rank={2} />
        <WaitingRail width={card} height={card * 1.5} />
      </Gutter>
    </ScreenScroll>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  below: { paddingTop: 14 },
  top: { paddingTop: 8 },
  barred: { paddingTop: 8 + HEADER.height + HEADER.foot },
  head: { marginBottom: 18 },
  subtitle: { marginTop: 8, maxWidth: 560 },
  toolbar: { marginBottom: 18 },
  waiting: { gap: 18, paddingTop: 8 },
});
