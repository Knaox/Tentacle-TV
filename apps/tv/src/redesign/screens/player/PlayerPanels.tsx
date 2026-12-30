import { memo } from "react";
import { EpisodesPanel } from "./EpisodesPanel";
import type { PlayerLabels, PlayerPanel } from "./playerTypes";
import { SettingsPanel } from "./SettingsPanel";
import { TracksPanel } from "./TracksPanel";

/** Le volet ouvert du lecteur : les épisodes, les pistes, ou la qualité. */

export interface PlayerPanelActions {
  onSelectSeason?: (id: string) => void;
  onSelectEpisode?: (id: string) => void;
  onSelectAudio?: (key: string) => void;
  onSelectSubtitle?: (key: string) => void;
  onSelectQuality?: (key: string) => void;
}

export const PlayerPanels = memo(function PlayerPanels({ panel, labels, live, ...actions }: PlayerPanelActions & {
  panel: PlayerPanel;
  labels: PlayerLabels;
  /** Faux pendant sa sortie : plus aucun geste n'y agit. */
  live: boolean;
}) {
  const on = <T,>(action: T): T | undefined => (live ? action : undefined);
  switch (panel.kind) {
    case "episodes":
      return (
        <EpisodesPanel
          model={panel.episodes}
          title={labels.episodes}
          onSelectSeason={on(actions.onSelectSeason)}
          onSelectEpisode={on(actions.onSelectEpisode)}
        />
      );
    case "tracks":
      return (
        <TracksPanel
          model={panel.tracks}
          labels={labels}
          onSelectAudio={on(actions.onSelectAudio)}
          onSelectSubtitle={on(actions.onSelectSubtitle)}
        />
      );
    case "settings":
      return <SettingsPanel model={panel.settings} labels={labels} onSelectQuality={on(actions.onSelectQuality)} />;
  }
});
