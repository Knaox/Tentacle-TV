/**
 * Ce que la coquille occupe autour d'une page : la barre et le mini-lecteur en bas, l'en-tête en haut, la
 * colonne à gauche sur tablette. Une page défile DESSOUS et laisse seulement ces marges à son contenu.
 */
import { useMemo } from "react";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useKitSize } from "../theme";
import { BAR, barFootprint } from "./barGeometry";
import { columnSpan } from "./columnGeometry";
import { headerFootprint } from "./headerSize";
import { useShell } from "./shellStore";

export { HEADER, headerFootprint } from "./headerSize";

export interface ShellInsets {
  /** Du haut de l'écran au premier contenu d'une racine d'onglet, en-tête compris. */
  top: number;
  bottom: number;
  left: number;
  right: number;
}

export function useShellInsets(): ShellInsets {
  const safe = useSafeAreaInsets();
  const { pad, wide } = useKitSize();
  const mini = useShell((s) => s.miniShown);
  const thin = useShell((s) => s.columnThin);
  return useMemo(() => ({
    top: headerFootprint(safe.top, pad),
    bottom: pad ? Math.max(safe.bottom, 20) + 50 : barFootprint(safe.bottom, mini) + BAR.breath,
    left: pad ? columnSpan(!wide || thin) : 0,
    right: 0,
  }), [safe.top, safe.bottom, pad, wide, mini, thin]);
}
