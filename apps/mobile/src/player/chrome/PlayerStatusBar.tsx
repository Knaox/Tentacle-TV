import { useEffect, useState } from "react";
import { AppState, Platform, StatusBar, useWindowDimensions } from "react-native";
import { TABLET_MIN_WIDTH } from "@/theme";
import { NavigationInk } from "@/kit/shell/NavigationInk";
import { setNavigationHidden } from "../../../modules/system-bars";
import { statusBarPlan } from "./statusBarPlan";

interface Props {
  /** Les commandes sont à l'écran (et ne sont pas en train de s'effacer). */
  controlsVisible: boolean;
  pipActive: boolean;
}

/**
 * La barre d'état du système pendant la lecture, DÉCLARATIVE : l'entrée de
 * React Native se pose par-dessus celle de l'app tant que le lecteur est
 * monté, et s'en retire à sa fermeture — la barre de l'app revient telle
 * qu'elle était (style, visibilité). En fondu, au rythme des commandes ;
 * transparente et par-dessus l'image (bord à bord) : rien ne se remet en page.
 */
export function PlayerStatusBar({ controlsVisible, pipActive }: Props) {
  const { width, height } = useWindowDimensions();
  const plan = statusBarPlan({
    os: Platform.OS,
    isTablet: Math.min(width, height) >= TABLET_MIN_WIDTH,
    landscape: width > height,
    controlsVisible,
    pipActive,
  });
  const front = useFront();
  const bare = front && !controlsVisible;
  // Android : ses boutons de navigation brillaient sur le film. Ils suivent les commandes, et reviennent à la fermeture.
  useEffect(() => { setNavigationHidden(bare); }, [bare]);
  useEffect(() => () => setNavigationHidden(false), []);
  return (
    <>
      <NavigationInk ink="light" />
      <StatusBar
        hidden={front && !plan.systemBar}
        animated
        showHideTransition="fade"
        barStyle="light-content"
        translucent
        backgroundColor="transparent"
      />
    </>
  );
}

/**
 * L'app est-elle devant ? Dès qu'elle s'en va, la barre d'état se rend au système, et se reprend au retour : partie sans elle,
 * une app d'iPad revient avec une marge du haut NULLE, que rien ne lui rend plus, et toutes ses pages passent sous l'heure.
 */
function useFront(): boolean {
  const [front, setFront] = useState(AppState.currentState !== "background");
  useEffect(() => {
    const heard = AppState.addEventListener("change", (state) => setFront(state === "active"));
    return () => heard.remove();
  }, []);
  return front;
}

/**
 * L'état « commandes à l'écran » vu par la barre d'état : faux dès que les
 * commandes COMMENCENT à s'effacer (`onFadeStart`), pas 300 ms plus tard —
 * barre et commandes partent ensemble.
 */
export function useChromeVisibility(overlayVisible: boolean): { shown: boolean; onFadeStart: () => void } {
  const [fading, setFading] = useState(false);
  useEffect(() => { setFading(false); }, [overlayVisible]);
  return { shown: overlayVisible && !fading, onFadeStart: () => setFading(true) };
}

/** iPhone couché : le système y retire sa barre, le lecteur montre l'heure et la batterie lui-même (`statusBarPlan`). */
export function useInlineClock(): boolean {
  const { width, height } = useWindowDimensions();
  return statusBarPlan({
    os: Platform.OS, isTablet: Math.min(width, height) >= TABLET_MIN_WIDTH, landscape: width > height, controlsVisible: true, pipActive: false,
  }).inlineClock;
}
