import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import { fonts } from "../../theme/tokens";
import { PlayerSheet, SheetColumn } from "./PlayerSheet";
import type { SettingsPanelModel } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * Le volet de la qualité : « Original » (le fichier tel quel, sa définition,
 * DV/HDR/Atmos), les paliers que le serveur convertit et leur débit, « Auto »
 * quand le plafond de débit a choisi ; ce qui aide à choisir, en tête et au
 * pied, sans rien de focalisable. Le volet, la croix et leurs groupes :
 * `PlayerSheet`, préfixe `settings`.
 * Clés : `settings:close` (la croix), `settings:quality:<clé>` ; groupes
 * `settings:panel` et `settings:back`.
 */

export interface SettingsPanelLabels {
  quality: string;
  auto: string;
  qualityGuideOriginal: string;
  qualityGuideConverted: string;
}

export const SettingsPanel = memo(function SettingsPanel({
  model,
  labels,
  onSelectQuality,
  onClose,
}: {
  model: SettingsPanelModel;
  labels: SettingsPanelLabels;
  onSelectQuality?: (key: string) => void;
  onClose?: () => void;
}) {
  return (
    <PlayerSheet
      prefix="settings"
      title={labels.quality}
      note={labels.qualityGuideOriginal}
      entry={model.quality.findIndex((option) => option.selected)}
      onClose={onClose}
    >
      <SheetColumn options={model.quality} keyPrefix="settings:quality" autoLabel={labels.auto} onSelect={onSelectQuality} />
      <Text style={styles.guide}>{labels.qualityGuideConverted}</Text>
    </PlayerSheet>
  );
});

const styles = StyleSheet.create({
  guide: { ...fonts.text[500], fontSize: 24, lineHeight: 33, paddingHorizontal: 26, paddingTop: 20, color: PLAYER.ink3 },
});
