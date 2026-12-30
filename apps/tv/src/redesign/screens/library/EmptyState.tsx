import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { BrandMark } from "../../brand/BrandMark";
import type { ArtworkPalette } from "../../color/artworkPalette";
import { PillButton } from "../../controls/PillButton";
import type { IconName } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";

/**
 * Un vide qui dit quoi faire, posé DANS la page (sous son en-tête) : ce qui se
 * passe à gauche, en grand, une phrase, et au moins une action — sur un
 * téléviseur, un écran sans rien de focalisable est un écran mort ; la mascotte
 * à droite, comme dans une page d'état (`StatePage`), en plus petit.
 *
 * Sert à « aucun titre pour ces filtres » (bibliothèque, Ma liste, Favoris) et
 * à Parcourir. Clés de focus : `empty:primary`, `empty:secondary`.
 */

export interface EmptyAction {
  label: string;
  icon?: IconName;
  onPress?: () => void;
}

export interface EmptyStateProps {
  /** Sans effet : le pictogramme d'avant. Reste accepté pour les appels d'avant. */
  icon?: IconName;
  title: string;
  message?: string;
  primary?: EmptyAction;
  secondary?: EmptyAction;
  /** Sans effet : la lumière d'avant. Reste acceptée pour les appels d'avant. */
  palette?: ArtworkPalette;
}

const TEXT_WIDTH = 900;
const MARK = 460;

export const EmptyState = memo(function EmptyState({ title, message, primary, secondary }: EmptyStateProps) {
  const { ink2 } = useSkin();
  return (
    <View style={styles.root}>
      <View style={styles.texts}>
        <DisplayTitle max={92} width={TEXT_WIDTH} lines={2}>{title}</DisplayTitle>
        {message ? <Text style={[styles.message, { color: ink2 }]}>{message}</Text> : null}
        {primary || secondary ? (
          <View style={styles.actions}>
            {primary ? <PillButton variant="primary" label={primary.label} icon={primary.icon} focusKey="empty:primary" onPress={primary.onPress} /> : null}
            {secondary ? <PillButton variant="glass" label={secondary.label} icon={secondary.icon} focusKey="empty:secondary" onPress={secondary.onPress} /> : null}
          </View>
        ) : null}
      </View>
      <View style={styles.mark} pointerEvents="none">
        <BrandMark size={MARK} />
      </View>
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", minHeight: MARK },
  texts: { width: TEXT_WIDTH },
  message: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginTop: 24, maxWidth: 760 },
  actions: { flexDirection: "row", gap: 16, marginTop: 40 },
  mark: { width: MARK, height: MARK, marginRight: 60 },
});
