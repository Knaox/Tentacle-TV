import type { ComponentType } from "react";
import { Redirect } from "expo-router";

/**
 * Essai des crochets du moteur (`useCoreQuery`, `useCoreGesture`…) — DÉVELOPPEMENT SEULEMENT. En production,
 * `__DEV__` est remplacé par `false` AVANT la collecte des dépendances : le `require` disparaît, l'essai n'entre
 * pas dans le paquet, et la route renvoie à l'accueil.
 */
const Trial: ComponentType | null = __DEV__
  ? require("../../src/dev/coreDataTrial/CoreDataTrialScreen").CoreDataTrialScreen
  : null;

export default function CoreDataTrialRoute() {
  return Trial ? <Trial /> : <Redirect href="/" />;
}
