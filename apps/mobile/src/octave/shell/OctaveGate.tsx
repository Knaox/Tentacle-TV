/**
 * Octave (mobile) — la PORTE du mode : rien d'Octave sans un serveur qui
 * déclare `music.library` et un compte qui a la musique et le droit « Accès à
 * Octave » (`useOctaveAvailability`, api-client). Règle partagée
 * `octaveStay.ts` : une panne n'est jamais une absence — hors ligne, ou
 * `/api/config` fini sans réponse (démarrage à froid sans réseau : capacités
 * vides), Octave reste et montre la musique gardée ; seule une absence ÉTABLIE
 * par un serveur qui a répondu éteint le mode et rend l'accueil de Tentacle,
 * sans erreur. Seules ces réponses établies entrent dans le miroir du prochain
 * lancement (`octaveMirrorNote`).
 *
 * Un lien qui lance l'app la monte avant que le stockage soit relu : elle ne sait encore ni à qui est l'app, ni quel est son
 * serveur, et n'en tire rien. Une fois ouverte, elle ne se referme que sur une absence établie : revenir à l'attente démontait
 * les pages, et elles repartaient de l'accueil sans le titre partagé.
 */

import { useEffect, useRef, useState, type ReactNode } from "react";
import { View } from "react-native";
import { octaveMirrorNote, octaveStayVerdict } from "@tentacle-tv/shared/octave/mode";
import { noteOctaveAvailability } from "../mode/octaveMirror";
import { useOctaveStorageRead } from "../mode/octaveModeStore";
import { useOctaveModeFacts } from "../mode/useOctaveModeFacts";
import { useLeaveOctave } from "../mode/useOctaveSwitch";
import { useTheme } from "@/theme";

export function OctaveGate({ children }: { children: ReactNode }) {
  const facts = useOctaveModeFacts();
  const { colors } = useTheme();
  const leave = useLeaveOctave();
  const read = useOctaveStorageRead();
  const verdict = read ? octaveStayVerdict(facts) : "open";
  const note = read ? octaveMirrorNote(facts) : null;
  const [opened, setOpened] = useState(false);
  if (verdict === "open" && !opened) setOpened(true);

  useEffect(() => {
    if (note !== null) noteOctaveAvailability(note);
  }, [note]);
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
