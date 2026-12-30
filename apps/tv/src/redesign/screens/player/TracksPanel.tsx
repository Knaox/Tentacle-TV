import { memo } from "react";
import { PlayerSheet, SheetColumn } from "./PlayerSheet";
import type { TracksPanelModel } from "./playerTypes";

/**
 * Le volet des pistes : l'audio, puis les sous-titres — rien d'autre (la
 * qualité a son bouton et son volet, `SettingsPanel`). Le volet, la croix et
 * leurs groupes : `PlayerSheet`, préfixe `tracks`.
 * Clés : `tracks:close` (la croix), `tracks:audio:<clé>`,
 * `tracks:subtitle:<clé>` ; groupes `tracks:panel` et `tracks:back`.
 */

export interface TracksPanelLabels {
  tracks: string;
  audio: string;
  subtitles: string;
  auto: string;
}

export const TracksPanel = memo(function TracksPanel({
  model,
  labels,
  onSelectAudio,
  onSelectSubtitle,
  onClose,
}: {
  model: TracksPanelModel;
  labels: TracksPanelLabels;
  onSelectAudio?: (key: string) => void;
  onSelectSubtitle?: (key: string) => void;
  onClose?: () => void;
}) {
  return (
    <PlayerSheet prefix="tracks" title={labels.tracks} entry={model.audio.findIndex((option) => option.selected)} onClose={onClose}>
      <SheetColumn title={labels.audio} options={model.audio} keyPrefix="tracks:audio" autoLabel={labels.auto} onSelect={onSelectAudio} />
      <SheetColumn title={labels.subtitles} options={model.subtitles} keyPrefix="tracks:subtitle" autoLabel={labels.auto} onSelect={onSelectSubtitle} />
    </PlayerSheet>
  );
});
