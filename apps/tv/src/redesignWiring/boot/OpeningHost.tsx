import { useEffect, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { BOOT_INK } from "@tentacle-tv/brand-intro-native";
import { readBootSoundSetting } from "../../lib/bootSoundSetting";
import { StillnessProvider } from "../../redesign/motion/stillness";
import { OpeningView } from "../../redesign/screens/overlays/OpeningView";
import { useSkin } from "../../redesign/skin/SkinProvider";
import { nativeOpening } from "./nativeOpening";
import { useNativeOpeningRun } from "./useNativeOpeningRun";
import { useOpeningRun } from "./useOpeningRun";

/**
 * L'OUVERTURE de l'artefact « Mue TV » autour de l'app : la page suivante se
 * pose DESSOUS, à sa taille, pleine et immobile (`StillnessProvider`) ;
 * l'ouverture la recouvre, puis s'efface. L'app n'est ni rognée, ni agrandie, ni
 * fondue, et ne change jamais d'arbre. L'ouverture partie, il n'en reste rien.
 *
 * Apple TV : le natif la joue déjà (`nativeOpening`), React ne dessine rien.
 * Ailleurs, ou si elle ne s'est pas jouée, `OpeningView`.
 */
export function OpeningHost({ children }: { children: ReactNode }) {
  const [soundWanted] = useState(readBootSoundSetting);
  const [played] = useState(() => nativeOpening.elapsed() !== null);
  const { bg, ink } = useSkin();
  useEffect(() => nativeOpening.wear(bg, ink), [bg, ink]);
  if (played) return <NativeStage soundWanted={soundWanted}>{children}</NativeStage>;
  return <OpeningStage soundWanted={soundWanted}>{children}</OpeningStage>;
}

function NativeStage({ soundWanted, children }: { soundWanted: Promise<boolean>; children: ReactNode }) {
  const landed = useNativeOpeningRun(soundWanted);
  return <Covered covered={!landed}>{children}</Covered>;
}

/** L'app, à sa taille, immobile tant que l'ouverture la recouvre. */
function Covered({ covered, children, over }: { covered: boolean; children: ReactNode; over?: ReactNode }) {
  const ground = useSkin().bg;
  return (
    <View style={[styles.root, { backgroundColor: ground }]}>
      <StillnessProvider value={covered}>
        <View style={StyleSheet.absoluteFill}>{children}</View>
      </StillnessProvider>
      {over}
    </View>
  );
}

/** La même, son choisi par l'appelant (le banc la joue muette). */
export function OpeningStage({ soundWanted, children }: { soundWanted: Promise<boolean>; children: ReactNode }) {
  const { scene, leave, waiting, landed } = useOpeningRun(soundWanted);
  return (
    <Covered covered={!landed} over={landed ? null : <OpeningView scene={scene} leave={leave} from={BOOT_INK} waiting={waiting} />}>
      {children}
    </Covered>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1 },
});
