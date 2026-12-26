import type { ComponentType } from "react";
import { Redirect } from "expo-router";

/**
 * Banc des mouvements : l'accueil factice et ses rangées. Développement et builds du chantier seulement
 * (`EXPO_PUBLIC_TENTACLE_GALLERY=1`) : le `require` disparaît d'une app livrée avant la collecte des dépendances.
 */
const Bench: ComponentType | null = __DEV__ || process.env.EXPO_PUBLIC_TENTACLE_GALLERY === "1"
  ? require("../../src/kit/shell/bench/MotionBench").MotionBenchHome
  : null;

export default function MotionBenchRoute() {
  return Bench ? <Bench /> : <Redirect href="/" />;
}
