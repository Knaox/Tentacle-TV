import type { ComponentType } from "react";
import { Redirect } from "expo-router";

/**
 * Banc des mouvements : une fiche, qui part de son affiche. Développement et builds du chantier seulement
 * (`EXPO_PUBLIC_TENTACLE_GALLERY=1`) : le `require` disparaît d'une app livrée avant la collecte des dépendances.
 */
const Bench: ComponentType | null = __DEV__ || process.env.EXPO_PUBLIC_TENTACLE_GALLERY === "1"
  ? require("../../src/kit/shell/bench/MotionBench").MotionBenchTitle
  : null;

export default function MotionBenchRoute() {
  return Bench ? <Bench /> : <Redirect href="/" />;
}
