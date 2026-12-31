/**
 * Octave (mobile) — la PORTE du mode : rien d'Octave sans un serveur qui a la musique et un compte qui a le droit d'y entrer. Le
 * moteur le dit (`octave.modeNow`, `../mode/octaveHere.ts`) : une panne n'est jamais une absence — hors ligne, ou serveur muet au
 * démarrage, Octave reste et montre la musique gardée ; seule une absence ÉTABLIE éteint le mode et rend l'accueil de Tentacle,
 * sans erreur.
 *
 * Un lien qui lance l'app la monte avant que le stockage soit relu et le moteur parti : elle attend, on ne sait encore ni à qui est
 * l'app, ni à qui parler. Une fois ouverte, elle ne se referme que sur une absence établie : revenir à l'attente démontait les
 * pages, et elles repartaient de l'accueil sans le titre partagé.
 */

import { useEffect, useRef, useState, type ReactNode } from "react";
import { View } from "react-native";
import { useTheme } from "@/theme";
import { useOctaveEntered, useOctaveHere } from "../mode/octaveHere";
import { useOctaveStorageRead } from "../mode/octaveModeStore";
import { useLeaveOctave } from "../mode/useOctaveSwitch";

export function OctaveGate({ children }: { children: ReactNode }) {
  const here = useOctaveHere();
  const { colors } = useTheme();
  const leave = useLeaveOctave();
  const verdict = useOctaveStorageRead() ? here.verdict : "wait";
  useOctaveEntered();
  const [opened, setOpened] = useState(false);
  if (verdict === "open" && !opened) setOpened(true);

  // Une seule sortie par montage : jamais un aller-retour Tentacle ↔ Octave en boucle.
  const left = useRef(false);
  useEffect(() => {
    if (verdict !== "leave" || left.current) return;
    left.current = true;
    leave();
  }, [verdict, leave]);

  if (verdict === "leave" || !opened) return <View style={{ flex: 1, backgroundColor: colors.surface.s0 }} />;
  return <>{children}</>;
}
