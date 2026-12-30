import { useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { BOOT_INK } from "@tentacle-tv/brand-intro-native";
import { readBootSoundSetting } from "../../lib/bootSoundSetting";
import { StillnessProvider } from "../../redesign/motion/stillness";
import { OpeningView } from "../../redesign/screens/overlays/OpeningView";
import { useSkin } from "../../redesign/skin/SkinProvider";
import { useOpeningRun } from "./useOpeningRun";

/**
 * L'OUVERTURE de l'artefact « Mue TV » autour de l'app : la page suivante se
 * pose DESSOUS, à sa taille, pleine et immobile (`StillnessProvider`) ;
 * l'ouverture la recouvre, puis s'efface. L'app n'est ni rognée, ni agrandie, ni
 * fondue, et ne change jamais d'arbre. L'ouverture partie, il n'en reste rien.
 */
export function OpeningHost({ children }: { children: ReactNode }) {
  const [soundWanted] = useState(readBootSoundSetting);
  return <OpeningStage soundWanted={soundWanted}>{children}</OpeningStage>;
}

/** La même, son choisi par l'appelant (le banc la joue muette). */
export function OpeningStage({ soundWanted, children }: { soundWanted: Promise<boolean>; children: ReactNode }) {
  const { scene, leave, waiting, landed } = useOpeningRun(soundWanted);
  const ground = useSkin().bg;
  return (
    <View style={[styles.root, { backgroundColor: ground }]}>
      <StillnessProvider value={!landed}>
        <View style={StyleSheet.absoluteFill}>{children}</View>
      </StillnessProvider>
      {landed ? null : <OpeningView scene={scene} leave={leave} from={BOOT_INK} waiting={waiting} />}
    </View>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1 },
});
