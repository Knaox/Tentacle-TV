/**
 * `<Sheet>` : une feuille se déclare là où elle sert, la coquille la pose au-dessus de la barre et de la
 * pile. Pas de `Modal` : elle vit dans la même fenêtre que l'app, se prend au doigt en plein mouvement, et
 * la page redevient touchable dès qu'elle part.
 */
import { useCallback, useContext, useEffect, useLayoutEffect, useMemo, useState, type ReactNode } from "react";
import { NavigationContext, NavigationRouteContext } from "@react-navigation/native";
import { LentSkin, SkinProvider, useSkinLoan, type SkinFace, type SkinMode } from "../../theme";
import { useOpenerTheme } from "./openerTheme";
import { claimSheetId, orphanSheet, putSheet, type SheetPlacement } from "./sheetStore";

export interface SheetProps {
  visible: boolean;
  /** L'utilisateur la referme (poussée, voile, Retour). */
  onClose: () => void;
  /** Elle a fini de partir. */
  onClosed?: () => void;
  placement?: SheetPlacement;
  /** La peau du film dont elle parle ; prop absente, celle de son écran. Donnée mais encore `undefined`, elle s'attend : la feuille la vêt en fondu. */
  face?: SkinFace;
  mode?: SkinMode;
  /**
   * La peau de l'APP, pas celle de l'écran : pour ce qui s'ouvre de l'en-tête. Posé sur une image, il est sombre en thème clair
   * aussi ; une feuille qui couvre la page ne doit pas l'être.
   */
  plain?: boolean;
  label?: string;
  children: ReactNode;
}

export function Sheet(props: SheetProps) {
  const { visible, onClose, onClosed, placement = "auto", face, mode, plain = false, label, children } = props;
  const [id] = useState(claimSheetId);
  const navigation = useContext(NavigationContext);
  const route = useContext(NavigationRouteContext);
  const loan = useSkinLoan();
  // D'après la PROP, pas sa valeur : des couleurs qui arrivent changeaient d'enveloppe, et React jetait la feuille en pleine
  // montée. Elle disparaissait, puis remontait du bas (Damien, 27/12 : « il revient derrière, puis il refait une transition »).
  const own = "face" in props || mode !== undefined;
  // Ce qu'on met dans une feuille navigue comme l'écran qui l'a ouverte, et porte sa peau, fondus compris.
  const themed = useOpenerTheme();
  const skin = useCallback((node: ReactNode) => themed(
    plain ? node : own ? <SkinProvider face={face} mode={mode}>{node}</SkinProvider> : <LentSkin loan={loan}>{node}</LentSkin>,
  ), [themed, plain, own, face, mode, loan]);
  const content = useMemo(() => (
    <NavigationContext.Provider value={navigation}>
      <NavigationRouteContext.Provider value={route}>{children}</NavigationRouteContext.Provider>
    </NavigationContext.Provider>
  ), [navigation, route, children]);

  useLayoutEffect(() => {
    putSheet({ id, visible, placement, skin, label, onClose, onClosed, content });
  }, [id, visible, placement, skin, label, onClose, onClosed, content]);
  useEffect(() => () => orphanSheet(id), [id]);
  return null;
}
