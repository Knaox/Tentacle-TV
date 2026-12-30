import { useEffect, useState, type ReactElement } from "react";
import { StyleSheet, Text, View } from "react-native";
import { createFocusStore } from "../../../src/platform/tvos/focus/focusStore";
import { FocusBindingProvider } from "../../../src/redesign/focus/focusBinding";
import { OfflineOverlay } from "../../../src/redesign/screens/overlays/OfflineOverlay";
import { ScreenErrorView } from "../../../src/redesign/screens/overlays/ScreenErrorView";
import { fonts } from "../../../src/redesign/theme/tokens";
import type { BenchScene } from "./types";

/**
 * CE QU'UN CALQUE CACHE À tvOS. Une vue posée par-dessus un bouton, même vide,
 * même `pointerEvents="none"`, le retire du focus : les flèches n'y mènent plus.
 * Le banc n'a pas de télécommande ; il éteint donc un bouton et regarde si tvOS
 * va de LUI-MÊME à l'autre, dans les deux sens, sans rien réclamer. À
 * photographier avec `--focus=none`.
 */

interface Step { label: string; page: ReactElement; off?: string; expected: string }
const NOBODY = "aucun";
const veiled = (page: ReactElement) => (
  <View style={StyleSheet.absoluteFill}>
    {page}
    <View pointerEvents="none" style={StyleSheet.absoluteFill} />
  </View>
);

const RETRY = "offline:retry";
const UNPAIR = "offline:unpair";
const STEPS: readonly Step[] = [
  { label: "témoin : hors ligne, sous un calque vide", page: veiled(<OfflineOverlay />), expected: NOBODY },
  { label: "hors ligne : Réessayer éteint, reste Déjumeler", page: <OfflineOverlay />, off: RETRY, expected: UNPAIR },
  { label: "hors ligne : Déjumeler éteint, reste Réessayer", page: <OfflineOverlay />, off: UNPAIR, expected: RETRY },
  { label: "armé, l'avis à l'écran : Réessayer éteint", page: <OfflineOverlay initialArmed />, off: RETRY, expected: UNPAIR },
  { label: "armé, l'avis à l'écran : Déjumeler éteint", page: <OfflineOverlay initialArmed />, off: UNPAIR, expected: RETRY },
  { label: "erreur d'écran : Réessayer éteint, reste Retour", page: <ScreenErrorView onBack={() => undefined} />, off: "screenError:retry", expected: "screenError:back" },
];
const STEP_MS = 1100;
const OFF = { native: { focusable: false, isTVSelectable: false } };

function CoveredTour() {
  const [found, setFound] = useState<string[]>([]);
  const step = STEPS[found.length];
  if (step) return <Played key={found.length} step={step} onDone={(key) => setFound((all) => [...all, key ?? NOBODY])} />;
  return (
    <View style={styles.table}>
      {STEPS.map(({ label, expected }, index) => {
        const right = found[index] === expected;
        return <Text key={label} style={[styles.line, { color: right ? "#7fe0a0" : "#ff7f7f" }]}>{`${right ? "✓" : "✗"}  ${label}  →  ${found[index]}`}</Text>;
      })}
    </View>
  );
}

function Played({ step, onDone }: { step: Step; onDone: (key: string | null) => void }) {
  const [store] = useState(() => {
    const made = createFocusStore();
    if (step.off) made.bind(step.off, OFF);
    return made;
  });
  useEffect(() => {
    const timer = setTimeout(() => onDone(store.focusedKey()), STEP_MS);
    return () => clearTimeout(timer);
    // Une étape se joue une fois, à son montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return <FocusBindingProvider bind={store.binder}>{step.page}</FocusBindingProvider>;
}

const styles = StyleSheet.create({
  table: { flex: 1, backgroundColor: "#120a1e", padding: 90, gap: 18 },
  line: { ...fonts.semibold, fontSize: 34, lineHeight: 48 },
});

export const COVERED_SCENES: BenchScene[] = [
  { id: "focus/calques", group: "Focus", label: "Ce qu'un calque cache à tvOS", settleMs: STEPS.length * (STEP_MS + 200) + 4000, render: () => <CoveredTour /> },
];
