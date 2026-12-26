/**
 * Une pièce de la coquille qui change de rectangle : UNE mise en page, puis Reanimated porte la vue de
 * l'ancien au nouveau sur le fil d'interface. Aucune mise en page par image, et le verre reste entier
 * (bords compris), ce qu'une échelle ou une découpe abîmerait.
 */
import { LinearTransition } from "react-native-reanimated";
import { EASE, TIME } from "../motion/springs";

export const MORPH = LinearTransition.duration(TIME.fold).easing(EASE);
