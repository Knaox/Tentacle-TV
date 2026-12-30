import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import type { IconName } from "../../icons/Icon";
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
 * volet. Le pied peut dire autre chose dessous (`footerNote` : le raccourci de
 * la feuille des saisons) — jamais focalisable.
 */

export interface FilterSheetProps {
  title: string;
  subtitle?: string;
  /** Sans effet : le volet a une seule largeur. Reste accepté pour les appels d'avant. */
  width?: number;
  applyLabel: string;
  /** Au dégradé (`brand`), ou un bouton simple quand elle ne fait que fermer (`glass`). */
  applyVariant?: "primary" | "brand" | "glass";
  applyIcon?: IconName;
  clearLabel?: string;
  /** Sous les boutons du pied : une indication, pas une cible. */
  footerNote?: ReactNode;
  onApply?: () => void;
  onClear?: () => void;
  children: ReactNode;
}

export const FilterSheet = memo(function FilterSheet({
  title,
  subtitle,
  applyLabel,
  applyVariant = "brand",
  applyIcon,
  clearLabel,
  footerNote,
  onApply,
  onClear,
  children,
}: FilterSheetProps) {
  return (
    <SidePanel title={title} note={subtitle}>
      <View style={styles.content}>{children}</View>
      <FocusGroup focusKey="sheet:footer" style={styles.footer}>
        <PillButton variant={applyVariant} icon={applyIcon} label={applyLabel} focusKey="sheet:apply" onPress={onApply} />
        {clearLabel ? <PillButton variant="glass" label={clearLabel} focusKey="sheet:clear" onPress={onClear} /> : null}
      </FocusGroup>
      {footerNote ? <View style={styles.note}>{footerNote}</View> : null}
    </SidePanel>
  );
});

const styles = StyleSheet.create({
  content: { flexShrink: 1 },
  footer: { flexDirection: "row", alignItems: "center", gap: 16, marginTop: 34, paddingHorizontal: 20 },
  note: { marginTop: 22, paddingHorizontal: 20 },
});
