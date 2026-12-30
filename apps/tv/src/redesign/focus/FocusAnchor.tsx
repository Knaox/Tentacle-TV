import { createContext, memo, useContext, type ReactNode } from "react";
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
 * Personne n'a à y penser : une page à barre le reçoit de son cadre (`PageHold`,
 * monté par `RedesignScreen` dès que l'écran n'a pas d'entrée) ; une page sans
 * barre, de `StatusPanel`. Seule une page sans barre NI panneau (un fond seul)
 * le pose elle-même.
 */
export const FocusAnchor = memo(function FocusAnchor({ focusKey = STATUS_ANCHOR_KEY, label }: { focusKey?: string; label?: string }) {
  return (
    <FocusTarget focusKey={focusKey} style={styles.anchor} accessibilityLabel={label}>
      {nothing}
    </FocusTarget>
  );
});

const nothing = () => null;

const HeldByFrame = createContext(false);

/** Le cadre de l'écran tient-il l'ancre ? Ce qui en poserait une (`StatusPanel`) s'en passe alors. */
export const useHeldByFrame = (): boolean => useContext(HeldByFrame);

/**
 * Le cadre d'une page à barre : il pose l'ancre quand l'écran la demande
 * (`anchored`, `useEntryFocus`), par-dessus la page et hors de ses mouvements —
 * elle ne dépend ni d'une silhouette, ni d'un panneau, ni d'un fondu.
 */
export function PageHold({ anchored, children }: { anchored: boolean; children: ReactNode }) {
  return (
    <HeldByFrame.Provider value>
      {children}
      {anchored ? <FocusAnchor /> : null}
    </HeldByFrame.Provider>
  );
}

const styles = StyleSheet.create({
  anchor: { position: "absolute", left: 168, top: 96, width: 24, height: 24 },
});
