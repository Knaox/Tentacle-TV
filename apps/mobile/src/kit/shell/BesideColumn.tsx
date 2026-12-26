/**
 * Un écran d'aujourd'hui dans la coquille neuve : il se pose À CÔTÉ de la colonne d'iPad, à la largeur qui
 * reste, et la barre du bas lui est dite comme un bord de l'écran — ce qu'il laissait à l'indicateur
 * d'accueil, il le laisse à la barre. Un écran refait (`bleed`) passe dessous : la coquille ne lui pose que ses
 * marges (`Gutter` du kit), il lit le reste dans `useShellInsets`.
 */
import { useMemo, type ReactElement } from "react";
import { StyleSheet, View } from "react-native";
import { SafeAreaInsetsContext, useSafeAreaInsets } from "react-native-safe-area-context";
import { RailWidthContext } from "@/theme";
import type { MotionStackOptions } from "../navigation/motionTypes";
import { GutterProvider, useKitSize } from "../theme";
import { barFootprint } from "./barGeometry";
import { COLUMN } from "./columnGeometry";
import { useShell } from "./shellStore";
import { useShellInsets } from "./useShellInsets";

interface BesideColumnProps {
  options: MotionStackOptions;
  /** Une racine (les onglets) compte elle-même avec la barre : ses écrans le font déjà. */
  root: boolean;
  children: ReactElement;
}

export function BesideColumn({ options, root, children }: BesideColumnProps) {
  const { left } = useShellInsets();
  const { pad } = useKitSize();
  const safe = useSafeAreaInsets();
  const mini = useShell((s) => s.miniShown);
  const alone = options.bleed === true || options.chrome === "none";
  const taken = alone ? 0 : left;
  const bottom = alone || root || pad ? safe.bottom : barFootprint(safe.bottom, mini);
  const insets = useMemo(() => ({ ...safe, bottom }), [safe, bottom]);
  const screen = <View style={[st.fill, { marginLeft: taken }]}>{children}</View>;
  return (
    <RailWidthContext.Provider value={taken}>
      <SafeAreaInsetsContext.Provider value={insets}>
        {options.bleed && options.chrome !== "none" && pad
          ? <GutterProvider left={left + COLUMN.gutter} right={PAGE_RIGHT}>{screen}</GutterProvider>
          : screen}
      </SafeAreaInsetsContext.Provider>
    </RailWidthContext.Provider>
  );
}

/** La marge droite d'une page de tablette. */
const PAGE_RIGHT = 44;

const st = StyleSheet.create({ fill: { flex: 1 } });
