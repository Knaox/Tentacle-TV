/**
 * Le champ de recherche de l'app. Sur téléphone il est DANS la barre (`active`) : la page n'en dessine pas,
 * elle lit le texte. Sur tablette, la page a le sien.
 */
import { useCallback } from "react";
import { useKitSize } from "../theme";
import { setShell, useShell } from "./shellStore";

export function useShellSearch(): { active: boolean; text: string; setText: (text: string) => void } {
  const { pad } = useKitSize();
  const text = useShell((s) => s.query);
  const setText = useCallback((next: string) => setShell({ query: next }), []);
  return { active: !pad, text, setText };
}
