import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { LIST_ROW } from "../../list/ListRow";
import { FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";

/**
 * La surface d'une ligne en deux cibles (la préconfiguration de la barre) :
 * rien au repos, un aplat blanc au focus, le liseré de la couleur vive quand on
 * la déplace. `children(dark)` : sur le blanc du focus, le texte passe au sombre.
 */
export function NavRowSurface({ focused, moving = false, children }: { focused: boolean; moving?: boolean; children: (dark: boolean) => ReactNode }) {
  const skin = useSkin();
  return (
    <View style={[styles.surface, { backgroundColor: focused ? FOCUS_WHITE : moving ? skin.fill2 : undefined }]}>
      {children(focused)}
      {moving ? <View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.ring, { borderColor: skin.key }]} /> : null}
    </View>
  );
}

const styles = StyleSheet.create({
  surface: { height: LIST_ROW.minHeight, borderRadius: LIST_ROW.radius },
  ring: { borderRadius: LIST_ROW.radius, borderWidth: 4 },
});
