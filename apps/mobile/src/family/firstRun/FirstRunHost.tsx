/**
 * LE PREMIER LANCEMENT d'un profil sur cet appareil, après « Qui regarde ? » : son code, son accueil, sa photo. Le moteur
 * dit les étapes dues (`firstRun`) et retient qu'on l'a vu ; ici, on les montre une à une. Décidé une fois par profil et
 * par lancement : une relecture en cours de route ne fait rien surgir. Il vit dans l'arbre, sous « Qui regarde ? ».
 */
import { useCallback, useEffect, useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import type { FirstRunStep } from "@tentacle-tv/core/generated/FirstRunStep";
import { SkinProvider } from "@/kit";
import { useBornInBootIntro } from "@/bootIntro/bootOverlays";
import { retainModal, whenNoModal } from "@/components/ui/modalGate";
import { useAppSession } from "@/session/useAppSession";
import { useStartupTurn } from "@/startup/startupTurn";
import { SETTLE_MS, useCalm } from "@/startup/useCalm";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { askFamily } from "../askFamily";
import { FirstRunPage } from "./FirstRunPage";

/** Au-delà, il ne retient plus l'app : il reviendra au prochain lancement. */
const MAX_WAIT_MS = 6_000;

interface Decision {
  subject: string;
  steps: readonly FirstRunStep[];
}

export function FirstRunHost() {
  const { userId } = useAppSession();
  const turn = useStartupTurn("firstRun");
  const calm = useCalm();
  const [decision, setDecision] = useState<Decision | null>(null);
  const [at, setAt] = useState(-1);
  const decided = decision !== null && decision.subject === userId;
  const steps = decided ? decision.steps : [];
  const step = at >= 0 ? steps[at] : undefined;
  const waiting = steps.length > 0 && at < 0;
  useReportStartupOverlay("firstRun", step || waiting ? "active" : decided || !userId ? "quiet" : "pending");

  useEffect(() => {
    if (!userId) return undefined;
    let settled = false;
    const settle = (due: readonly FirstRunStep[]) => {
      if (settled) return;
      settled = true;
      setAt(-1);
      setDecision({ subject: userId, steps: due });
    };
    const timer = setTimeout(() => settle([]), MAX_WAIT_MS);
    void askFamily({ domain: "family", type: "firstRun" }).then((answer) => settle(answer.ok && answer.data.subjectId === userId ? answer.data.steps : []));
    return () => {
      settled = true;
      clearTimeout(timer);
    };
  }, [userId]);

  useEffect(() => {
    if (!waiting || !turn || !calm) return undefined;
    let gone = false;
    const timer = setTimeout(() => whenNoModal(() => { if (!gone) setAt(0); }), SETTLE_MS);
    return () => {
      gone = true;
      clearTimeout(timer);
    };
  }, [waiting, turn, calm]);

  const next = useCallback((skipped: boolean) => {
    if (!step) return;
    void askFamily({ domain: "family", type: "firstRunStepDone", step, skipped });
    if (at + 1 >= steps.length) void askFamily({ domain: "family", type: "firstRunDone" });
    setAt(at + 1);
  }, [step, at, steps.length]);

  if (!step) return null;
  return (
    <Animated.View entering={FadeIn.duration(260)} exiting={FadeOut.duration(260)} style={st.over}>
      <SkinProvider><Held /><FirstRunPage key={step} step={step} position={at + 1} total={steps.length} onNext={next} /></SkinProvider>
    </Animated.View>
  );
}

/** Les autres fenêtres attendent qu'il soit fini ; né pendant l'ouverture, la caméra plonge en lui. */
function Held() {
  useBornInBootIntro("firstRun");
  useEffect(() => retainModal(), []);
  return null;
}

const st = StyleSheet.create({
  over: { ...StyleSheet.absoluteFillObject, zIndex: 88, elevation: 88 },
});
