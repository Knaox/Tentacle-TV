import type { ComponentType } from "react";
import { Redirect } from "expo-router";

/**
 * Banc des mouvements de l'app (pile, feuilles, gestes, barre) — il n'entre que dans l'app de développement
 * et dans les builds du chantier (`EXPO_PUBLIC_TENTACLE_GALLERY=1`), jamais dans une app livrée : le `require`
 * disparaît avant la collecte des dépendances.
 */
const Bench: ComponentType | null = __DEV__ || process.env.EXPO_PUBLIC_TENTACLE_GALLERY === "1"
  ? require("../../src/kit/navigation/bench/MotionBenchScreen").MotionBenchScreen
  : null;

export default function MotionBenchRoute() {
  return Bench ? <Bench /> : <Redirect href="/" />;
}
