/**
 * « Qui regarde ? » À L'OUVERTURE, posé par-dessus toute l'app, une fois à la racine — connexion comprise : l'app tuée sur
 * le choix y revient, même quand aucune session n'est ouverte (en direct, la session relue s'est refermée). Il vit dans
 * l'arbre, jamais dans une `Modal` : c'est en lui que plonge la caméra de l'ouverture.
 */
import { useCallback, useEffect, useState, useSyncExternalStore } from "react";
import { StyleSheet } from "react-native";
import Animated, { FadeOut } from "react-native-reanimated";
import { useRouter } from "expo-router";
import { useCoreEvent } from "@tentacle-tv/api-client";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { useBornInBootIntro } from "@/bootIntro/bootOverlays";
import { retainModal } from "@/components/ui/modalGate";
import { isOctaveMode } from "@/octave/mode/octaveModeStore";
import { homeAfterProfileSwitch, manageProfilesPath } from "@/octave/mode/profileSwitchPaths";
import { setManualOffline } from "@/offline/connectivityStore";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { askFamily } from "../askFamily";
import { returnToAccountOffline } from "../profiles/returnToAccount";
import { arrived } from "./arrival";
import { signInOn } from "./signInOn";
import { askGate, reloadGate } from "./whoAsks";
import { closeWhoGate, holdWhoGate, readWhoGate, subscribeWhoGate } from "./whoGate";
import { CoversPages } from "@/kit/shell/PagesUnder";
import { WhoPicker } from "./WhoPicker";

export function WhoGateHost() {
  const { phase, board } = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate);
  const ask = useCallback(() => void askGate(), []);
  useEffect(ask, [ask]);
  // Une session relue, une connexion, un profil fermé par le serveur : le moteur sait si la question se pose.
  useCoreEvent("session", "changed", ask);
  useCoreEvent("session", "profileEnded", ask);
  useReportStartupOverlay("profiles", phase === "open" ? "active" : phase === "asking" ? "pending" : "quiet");
  if (phase !== "open" || !board) return null;
  return (
    <Animated.View exiting={FadeOut.duration(260)} accessibilityViewIsModal style={st.over}>
      <OpenGate />
    </Animated.View>
  );
}

function OpenGate() {
  const { board } = useSyncExternalStore(subscribeWhoGate, readWhoGate, readWhoGate);
  const router = useRouter();
  const [failed, setFailed] = useState(false);
  // Né pendant l'ouverture, c'est en lui que la caméra plonge.
  useBornInBootIntro("profiles");
  // Les autres recouvrements attendent qu'on ait choisi.
  useEffect(() => retainModal(), []);

  const reload = useCallback(async () => {
    const ok = await reloadGate();
    setFailed(!ok);
    return ok;
  }, []);
  const opened = useCallback((tile: WhoTile, switched: boolean, managing: boolean) => {
    const octave = isOctaveMode();
    if (switched) router.replace(homeAfterProfileSwitch(octave) as never);
    if (managing) router.push(manageProfilesPath(octave) as never);
    arrived(tile, () => closeWhoGate());
  }, [router]);
  const signIn = useCallback((serverUrl: string, name: string) => {
    signInOn(serverUrl, name);
    closeWhoGate();
  }, []);
  /** « Continuer hors ligne » : au nom du compte de l'appareil, jamais d'un profil. */
  const leave = useCallback(async () => {
    await returnToAccountOffline();
    setManualOffline(true);
    void askFamily({ domain: "family", type: "whoSettle" });
    router.replace(homeAfterProfileSwitch(false) as never);
    closeWhoGate();
  }, [router]);

  return (
    <>
      <CoversPages />
      <WhoPicker board={board} failed={failed} onOpened={opened} onSignIn={signIn} onReload={reload} onLeave={() => void leave()} onBusy={holdWhoGate} />
    </>
  );
}

const st = StyleSheet.create({
  // Au-dessus de la pile et des voiles de l'app ; sous l'attente du démarrage (zIndex 100).
  over: { ...StyleSheet.absoluteFillObject, zIndex: 90, elevation: 90 },
});
