/**
 * LE PREMIER LANCEMENT d'un profil sur cet appareil, après « Qui regarde ? » : son code, son accueil, sa photo. Le moteur
 * dit les étapes dues (`firstRun`) et retient qu'on l'a vu ; ici, on les montre une à une. Décidé une fois par profil et
 * par lancement : une relecture en cours de route ne fait rien surgir. Il vit dans l'arbre, sous « Qui regarde ? ».
 */
import { useCallback, useEffect, useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { FadeIn, FadeOut } from "react-native-reanimated";
import { SkinProvider } from "@/kit";
import { useBornInBootIntro } from "@/bootIntro/bootOverlays";
import { retainModal, whenNoModal } from "@/components/ui/modalGate";
import { useConnectivity } from "@/offline/useConnectivity";
import { useAppSession } from "@/session/useAppSession";
import { useStartupTurn } from "@/startup/startupTurn";
import { SETTLE_MS, useCalm } from "@/startup/useCalm";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { askFamily } from "../askFamily";
import { CoversPages } from "@/kit/shell/PagesUnder";
import { FirstRunPage } from "./FirstRunPage";
import { firstRunStage } from "./firstRunStage";
import { useDueSteps } from "./useDueSteps";

export function FirstRunHost() {
  const { userId } = useAppSession();
  const turn = useStartupTurn("firstRun");
  const calm = useCalm();
  const due = useDueSteps(userId);
  const total = due?.length ?? 0;
  const [at, setAt] = useState(-1);
  // Une autre personne : son premier lancement repart du début.
  useEffect(() => setAt(-1), [userId]);
  const { step, waiting } = firstRunStage(due, at, useConnectivity().state === "online");
  useReportStartupOverlay("firstRun", step || waiting ? "active" : due || !userId ? "quiet" : "pending");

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
    if (at + 1 >= total) void askFamily({ domain: "family", type: "firstRunDone" });
    setAt(at + 1);
  }, [step, at, total]);

  if (!step) return null;
  return (
    <Animated.View entering={FadeIn.duration(260)} exiting={FadeOut.duration(260)} accessibilityViewIsModal style={st.over}>
      <CoversPages />
      <SkinProvider><Held /><FirstRunPage key={step} step={step} position={at + 1} total={total} onNext={next} /></SkinProvider>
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
