import { memo } from "react";
import { StyleSheet } from "react-native";
import { STATUS_ANCHOR_KEY } from "@tentacle-tv/tv-core";
import { FocusTarget } from "./FocusTarget";

/**
 * Ce qui TIENT le focus quand une page n'a encore rien à viser — un chargement,
 * une étape qui attend : un point invisible, dans la marge. Sans lui, tvOS n'a
 * plus de focus : les flèches ne mènent nulle part, et le Retour, que l'écran ne
 * reçoit plus, FERME l'application. À démonter dès que la page a une vraie
 * cible : on ne doit jamais pouvoir y monter.
 *
 * Il ne demande RIEN : ni préférence, ni réclamation — la barre ouverte et un
 * volet gardent leur focus. C'est l'entrée de l'écran qui le vise à l'arrivée
 * (`STATUS_ANCHOR_KEY`), et qui passe ensuite au contenu.
 *
 * `StatusPanel` le pose de lui-même ; une page qui attend sans panneau (un fond
 * seul, une silhouette) le pose elle-même.
 */
export const FocusAnchor = memo(function FocusAnchor({ focusKey = STATUS_ANCHOR_KEY, label }: { focusKey?: string; label?: string }) {
  return (
    <FocusTarget focusKey={focusKey} style={styles.anchor} accessibilityLabel={label}>
      {nothing}
    </FocusTarget>
  );
});

const nothing = () => null;

const styles = StyleSheet.create({
  anchor: { position: "absolute", left: 168, top: 96, width: 24, height: 24 },
});
