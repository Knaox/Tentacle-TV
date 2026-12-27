import type { ComponentType } from "react";
import { Redirect } from "expo-router";

/**
 * « Regarder ensemble » dans chacun de ses états, sans personne en face — DÉVELOPPEMENT SEULEMENT. En production, `__DEV__` est
 * remplacé par `false` AVANT la collecte des dépendances : le `require` disparaît, et la route renvoie à l'accueil.
 */
const Stage: ComponentType | null = __DEV__ ? require("../../src/dev/roomStage/RoomStageScreen").RoomStageScreen : null;

export default function RoomStageRoute() {
  return Stage ? <Stage /> : <Redirect href="/" />;
}
