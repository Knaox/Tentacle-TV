import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { SidePanel } from "../../panel/SidePanel";

/**
 * La grande liste d'un filtre : LE volet, à droite (`SidePanel`) — son titre,
 * une ligne d'aide, le contenu (cases, choix, bornes, paliers), puis son pied :
 * « Voir N titres » au dégradé, qui referme, et « Effacer ». Menu (Retour)
 * referme aussi : c'est l'intégration qui l'écoute.
 *
 * Le contenu prend la hauteur qui reste et défile s'il déborde ; le pied, lui,
 * reste en vue. Clés de focus : `sheet:apply`, `sheet:clear` (le contenu pose
 * les siennes) ; le groupe `sheet:footer` les réunit, sur toute la largeur du
 * volet.
 */

export interface FilterSheetProps {
  title: string;
  subtitle?: string;
  applyLabel: string;
  clearLabel?: string;
  onApply?: () => void;
  onClear?: () => void;
  children: ReactNode;
}

export const FilterSheet = memo(function FilterSheet({
  title,
  subtitle,
  applyLabel,
  clearLabel,
  onApply,
  onClear,
  children,
}: FilterSheetProps) {
  return (
    <SidePanel title={title} note={subtitle}>
      <View style={styles.content}>{children}</View>
      <FocusGroup focusKey="sheet:footer" style={styles.footer}>
        <PillButton variant="brand" label={applyLabel} focusKey="sheet:apply" onPress={onApply} />
        {clearLabel ? <PillButton variant="glass" label={clearLabel} focusKey="sheet:clear" onPress={onClear} /> : null}
      </FocusGroup>
    </SidePanel>
  );
});

const styles = StyleSheet.create({
  content: { flexShrink: 1 },
  footer: { flexDirection: "row", alignItems: "center", gap: 16, marginTop: 34, paddingHorizontal: 20 },
});
