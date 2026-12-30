import { useEffect, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useSharedValue } from "react-native-reanimated";
import { BOOT_INK, bootIntroGate } from "@tentacle-tv/brand-intro-native";
import { OPENING } from "../../../../src/redesign/screens/overlays/openingTiming";
import { OpeningView } from "../../../../src/redesign/screens/overlays/OpeningView";
import { OpeningStage } from "../../../../src/redesignWiring/boot/OpeningHost";
import { HOME_SCENES } from "../homeScenes";
import type { BenchScene } from "../types";
import { lettre } from "./lettreScene";

/** L'ouverture figée à un instant ; `leave` : son effacement sur l'accueil, posé dessous. */
function Opening({ at, leave = 0 }: { at: number; leave?: number }) {
  const scene = useSharedValue(at);
  const leaving = useSharedValue(leave);
  return <OpeningView scene={scene} leave={leaving} from={BOOT_INK} />;
}

/** Le vrai déroulé, muet : l'accueil se dit prêt au bout de `readyMs`, l'ouverture part, et il ne reste que lui. */
function Played({ readyMs, children }: { readyMs: number; children: ReactNode }) {
  const [silent] = useState(() => Promise.resolve(false));
  useEffect(() => {
    bootIntroGate.reportScreen("Home", "loading");
    bootIntroGate.reportRoute("Home");
    const timer = setTimeout(() => bootIntroGate.reportScreen("Home", "ready"), readyMs);
    return () => clearTimeout(timer);
  }, [readyMs]);
  return <OpeningStage soundWanted={silent}>{children}</OpeningStage>;
}

/** La page 01 : l'ouverture, posée. */
export const OUVERTURE: BenchScene[] = [
  lettre("ouverture", "Ouverture", { focus: [], render: () => <Opening at={OPENING.posedAt} /> }),
];

const STEPS: readonly [string, number, number, string][] = [
  ["0000", 0, 0, "La première image : l'écran de lancement"],
  ["0120", 120, 0, "La mascotte arrive"],
  ["0700", 700, 0, "Le nom paraît"],
  ["fondu", OPENING.posedAt + OPENING.leaveMs / 2, 0.5, "Le fondu vers l'accueil, à mi-chemin"],
];

/** Ses étapes, l'accueil du banc dessous ; puis jouée d'une traite, et l'accueil qui se fait attendre. */
export const OPENING_SCENES: BenchScene[] = [
  ...STEPS.map(([id, at, leave, label]): BenchScene => ({
    id: `ouverture-artefact/${id}`,
    group: "Ouverture",
    label,
    settleMs: 1500,
    render: (data) => (
      <View style={StyleSheet.absoluteFill}>
        {HOME_SCENES[0]?.render(data)}
        <Opening at={at} leave={leave} />
      </View>
    ),
  })),
  {
    id: "ouverture-artefact/jouee",
    group: "Ouverture",
    label: "Jouée, l'accueil prêt d'emblée : il ne reste que lui",
    settleMs: 4000,
    render: (data) => <Played readyMs={0}>{HOME_SCENES[0]?.render(data)}</Played>,
  },
  {
    id: "ouverture-artefact/attente",
    group: "Ouverture",
    label: "L'accueil se fait attendre",
    settleMs: 4000,
    render: (data) => <Played readyMs={60_000}>{HOME_SCENES[0]?.render(data)}</Played>,
  },
];
