import { memo } from "react";
import { PlayerSheet, SheetColumn } from "./PlayerSheet";
import type { PlayerLabels, SettingsPanelModel } from "./playerTypes";

/**
 * Le volet de la qualité : « Original » (le fichier tel quel, sa définition,
 * son HDR, son débit), puis les paliers que le serveur convertit et leur débit,
 * « Auto » quand le plafond de débit a choisi ; ce qui aide à choisir, sous le
 * titre. Le volet : `PlayerSheet`, préfixe `settings`. Clés :
 * `settings:quality:<clé>` ; groupe `settings:panel`.
 */
export const SettingsPanel = memo(function SettingsPanel({ model, labels, onSelectQuality }: {
  model: SettingsPanelModel;
  labels: Pick<PlayerLabels, "quality" | "qualityNote" | "auto">;
  onSelectQuality?: (key: string) => void;
}) {
  return (
    <PlayerSheet prefix="settings" title={labels.quality} note={labels.qualityNote} entry={model.quality.findIndex((option) => option.selected)}>
      <SheetColumn options={model.quality} keyPrefix="settings:quality" autoLabel={labels.auto} onSelect={onSelectQuality} />
    </PlayerSheet>
  );
});
