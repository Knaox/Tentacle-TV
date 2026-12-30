import { useRef, type ReactNode } from "react";
import { Modal, StyleSheet, View } from "react-native";
import { useExit } from "./useMotion";

/**
 * Une `Modal` de menu — un volet, une liste de choix, le menu d'une entrée de la
 * barre — qui garde sa DERNIÈRE valeur le temps de se retirer.
 *
 * Ouverte tant que `value` est là. `value` retombé à `null`, elle s'en va d'un
 * coup, comme dans l'artefact « Mue TV » : le retour, c'est la page qui le joue
 * en reprenant sa place (`PageBody`). Un fondu de tout l'écran demandait en plus
 * une surface de sa taille.
 *
 * `onExited` part juste avant le retrait : le moment de dire où le focus revient.
 * `leaving` reste donné à l'appelant : aucun geste n'agit plus.
 */
export function FadingModal<T>({
  value,
  onRequestClose,
  onExited,
  children,
}: {
  value: T | null;
  /** Menu (Retour) dans la Modal : son propre contrôleur le reçoit. */
  onRequestClose: () => void;
  onExited?: () => void;
  children: (value: T, leaving: boolean) => ReactNode;
}) {
  const last = useRef<T | null>(null);
  if (value !== null) last.current = value;
  const exit = useExit(value !== null, 0, onExited);
  if (!exit.mounted || last.current === null) return null;
  return (
    <Modal visible transparent animationType="none" onRequestClose={onRequestClose}>
      <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
        {children(last.current, exit.leaving)}
      </View>
    </Modal>
  );
}
