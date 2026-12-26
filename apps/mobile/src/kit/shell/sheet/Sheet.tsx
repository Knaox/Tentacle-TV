/**
 * `<Sheet>` : une feuille se déclare là où elle sert, la coquille la pose au-dessus de la barre et de la
 * pile. Pas de `Modal` : elle vit dans la même fenêtre que l'app, se prend au doigt en plein mouvement, et
 * la page redevient touchable dès qu'elle part.
 */
import { useContext, useEffect, useLayoutEffect, useMemo, useState, type ReactNode } from "react";
import { NavigationContext, NavigationRouteContext } from "@react-navigation/native";
import type { SkinFace, SkinMode } from "../../theme";
import { claimSheetId, orphanSheet, putSheet, type SheetPlacement } from "./sheetStore";

export interface SheetProps {
  visible: boolean;
  /** L'utilisateur la referme (poussée, voile, Retour). */
  onClose: () => void;
  /** Elle a fini de partir. */
  onClosed?: () => void;
  placement?: SheetPlacement;
  /** La peau du film dont elle parle ; absente, celle du thème. */
  face?: SkinFace;
  mode?: SkinMode;
  label?: string;
  children: ReactNode;
}

export function Sheet({ visible, onClose, onClosed, placement = "auto", face, mode, label, children }: SheetProps) {
  const [id] = useState(claimSheetId);
  const navigation = useContext(NavigationContext);
  const route = useContext(NavigationRouteContext);
  // Ce qu'on met dans une feuille navigue comme l'écran qui l'a ouverte.
  const content = useMemo(() => (
    <NavigationContext.Provider value={navigation}>
      <NavigationRouteContext.Provider value={route}>{children}</NavigationRouteContext.Provider>
    </NavigationContext.Provider>
  ), [navigation, route, children]);

  useLayoutEffect(() => {
    putSheet({ id, visible, placement, face, mode, label, onClose, onClosed, content });
  }, [id, visible, placement, face, mode, label, onClose, onClosed, content]);
  useEffect(() => () => orphanSheet(id), [id]);
  return null;
}
