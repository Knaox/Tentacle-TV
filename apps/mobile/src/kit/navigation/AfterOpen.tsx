/**
 * Ce qui est sous le pli d'un écran qui s'ouvre. Une page montée d'un bloc coûte UNE image de plusieurs dizaines de
 * millisecondes, en plein vol : l'œil la voit. Le haut de la page se monte pendant que l'image grandit ; ceci attend
 * qu'elle soit arrivée, et paraît en fondu.
 */
import { useState, type ReactNode } from "react";
import { View } from "react-native";
import Animated, { FadeIn, runOnJS, useAnimatedReaction, useSharedValue } from "react-native-reanimated";
import { TIME } from "../motion";
import { useScreenHandle } from "./screenContext";

/** Arrivé pour l'œil : le ressort n'a plus que quelques points à faire. */
const ARRIVED = 0.985;

/** Vrai dès que l'écran est ouvert ; un écran déjà là à son premier rendu (lancement, lien profond) l'est tout de suite. */
export function useOpened(): boolean {
  const entry = useScreenHandle()?.entry ?? null;
  const [opened, setOpened] = useState(entry === null || entry.opened);
  const still = useSharedValue(1);
  const progress = entry?.p ?? still;
  useAnimatedReaction(
    () => progress.value >= ARRIVED,
    (arrived, before) => { if (arrived && !before && !opened) runOnJS(setOpened)(true); },
    [progress, opened],
  );
  return opened;
}

interface AfterOpenProps {
  /** La place gardée en attendant : ce qui suit ne saute pas. */
  height?: number;
  children: ReactNode;
}

export function AfterOpen({ height = 0, children }: AfterOpenProps) {
  const opened = useOpened();
  if (!opened) return height ? <View style={{ height }} /> : null;
  return <Animated.View entering={FadeIn.duration(TIME.tab)}>{children}</Animated.View>;
}
