import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { FocusGroup } from "../../focus/FocusGroup";
import { SidePanel } from "../../panel/SidePanel";
import { EpisodeList } from "./EpisodeList";
import { EPISODE_ROW_HEIGHT } from "./EpisodeRow";
import { SheetHeader } from "./PlayerSheet";
import type { EpisodesPanelModel } from "./playerTypes";
import { SeasonTabs } from "./SeasonTabs";
import { PLAYER, PLAYER_SKIN } from "./surfaces";

/**
 * Le volet « Épisodes » du lecteur : la croix Retour et la série, les saisons,
 * puis les épisodes, ouverts sur celui qui se lit (liste virtualisée,
 * `EpisodeList`). Chargement : des lignes fantômes, fixes.
 * Clés : `episodes:close`, `episodes:season:<n>`, `episodes:episode:<n>` (rang
 * dans la bande, rang dans la saison). Groupes : `episodes:panel` — tout le
 * volet, où l'intégration retient le focus ; `episodes:header` — l'en-tête,
 * qui peut renvoyer toute montée vers la croix ; `episodes:seasons` — la bande
 * des saisons (`SeasonTabs`).
 */

function GhostRows() {
  return (
    <View>
      {[0, 1, 2, 3].map((i) => (
        <View key={i} style={styles.ghostRow}>
          <View style={styles.ghostThumb} />
          <View style={styles.ghostText}>
            <View style={[styles.ghostLine, styles.ghostTitle]} />
            <View style={styles.ghostLine} />
          </View>
        </View>
      ))}
    </View>
  );
}

export const EpisodesPanel = memo(function EpisodesPanel({
  model,
  labels,
  onSelectSeason,
  onSelectEpisode,
  onClose,
}: {
  model: EpisodesPanelModel;
  labels: { episodes: string; nowPlaying: string };
  onSelectSeason?: (id: string) => void;
  onSelectEpisode?: (id: string) => void;
  onClose?: () => void;
}) {
  return (
    <FocusGroup focusKey="episodes:panel" style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <SidePanel
        skin={PLAYER_SKIN}
        header={(
          <FocusGroup focusKey="episodes:header">
            <SheetHeader closeKey="episodes:close" title={model.seriesTitle || labels.episodes} onClose={onClose} />
          </FocusGroup>
        )}
      >
        <SeasonTabs seasons={model.seasons} activeId={model.activeSeasonId} onSelect={onSelectSeason} />
        {model.loading ? (
          <GhostRows />
        ) : (
          // Une liste par saison (clé) : l'ouverture sur l'épisode en cours se
          // recalcule à chaque changement, sans reste de la précédente.
          <EpisodeList
            key={model.activeSeasonId}
            episodes={model.episodes}
            nowPlayingLabel={labels.nowPlaying}
            onSelectEpisode={onSelectEpisode}
          />
        )}
      </SidePanel>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  ghostRow: { height: EPISODE_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 22, paddingHorizontal: 26 },
  ghostThumb: { width: 178, height: 100, borderRadius: 13, backgroundColor: PLAYER.fill },
  ghostText: { flex: 1, gap: 14 },
  ghostLine: { width: 210, height: 18, borderRadius: 9, backgroundColor: PLAYER.fill },
  ghostTitle: { width: 300, height: 24, borderRadius: 12 },
});
