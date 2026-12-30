import { memo } from "react";
import { PlayerSheet, SheetColumn } from "./PlayerSheet";
import type { PlayerLabels, TracksPanelModel } from "./playerTypes";

/**
 * Le volet des pistes : l'audio, puis les sous-titres — rien d'autre. Une
 * vidéo sans piste audio ne montre que ses sous-titres. Le volet : `PlayerSheet`,
 * préfixe `tracks`. Clés : `tracks:audio:<clé>`, `tracks:subtitle:<clé>` ;
 * groupe `tracks:panel`.
 */
export const TracksPanel = memo(function TracksPanel({ model, labels, onSelectAudio, onSelectSubtitle }: {
  model: TracksPanelModel;
  labels: Pick<PlayerLabels, "tracks" | "audio" | "subtitles" | "auto">;
  onSelectAudio?: (key: string) => void;
  onSelectSubtitle?: (key: string) => void;
}) {
  return (
    <PlayerSheet prefix="tracks" title={labels.tracks} entry={model.audio.findIndex((option) => option.selected)}>
      {model.audio.length ? (
        <SheetColumn title={labels.audio} options={model.audio} keyPrefix="tracks:audio" autoLabel={labels.auto} onSelect={onSelectAudio} />
      ) : null}
      <SheetColumn title={labels.subtitles} options={model.subtitles} keyPrefix="tracks:subtitle" autoLabel={labels.auto} onSelect={onSelectSubtitle} />
    </PlayerSheet>
  );
});
