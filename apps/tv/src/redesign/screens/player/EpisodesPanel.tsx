import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusTarget } from "../../focus/FocusTarget";
import { SidePanel } from "../../panel/SidePanel";
import { EpisodeList } from "./EpisodeList";
import { EPISODE_ROW_HEIGHT } from "./EpisodeRow";
import type { EpisodesPanelModel } from "./playerTypes";
import { SeasonTabs } from "./SeasonTabs";
import { PLAYER, PLAYER_SKIN } from "./surfaces";

/**
 * Le volet « Épisodes » du lecteur : la série, ses saisons en pastilles, puis
 * les épisodes, ouverts sur celui qui se lit (liste virtualisée,
 * `EpisodeList`). Retour le ferme. Chargement : des lignes fantômes, fixes.
 * Clés : `episodes:season:<n>`, `episodes:episode:<n>` (rang dans la bande,
 * rang dans la saison), `episodes:waiting` (les fantômes : le focus y attend
 * les épisodes, sans que rien ne s'y dessine). Groupes : `episodes:panel` —
 * tout le volet, où l'intégration retient le focus ; `episodes:seasons` — la
 * bande des saisons (`SeasonTabs`).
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

export const EpisodesPanel = memo(function EpisodesPanel({ model, title, onSelectSeason, onSelectEpisode }: {
  model: EpisodesPanelModel;
  /** Le titre d'un épisode sans série (« Épisodes »). */
  title: string;
  onSelectSeason?: (id: string) => void;
  onSelectEpisode?: (id: string) => void;
}) {
  return (
    <FocusGroup focusKey="episodes:panel" style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <SidePanel skin={PLAYER_SKIN} title={model.seriesTitle || title}>
        <SeasonTabs seasons={model.seasons} activeId={model.activeSeasonId} onSelect={onSelectSeason} />
        {model.loading ? (
          <FocusTarget focusKey="episodes:waiting" form="row" accessibilityLabel={title}>
            {() => <GhostRows />}
          </FocusTarget>
        ) : (
          // Une liste par saison (clé) : l'ouverture sur l'épisode en cours se
          // recalcule à chaque changement, sans reste de la précédente.
          <EpisodeList key={model.activeSeasonId} episodes={model.episodes} onSelectEpisode={onSelectEpisode} />
        )}
      </SidePanel>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  ghostRow: { height: EPISODE_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 22, paddingHorizontal: 26 },
  ghostThumb: { width: 178, height: 100, borderRadius: 13, borderCurve: "circular", backgroundColor: PLAYER.fill },
  ghostText: { flex: 1, gap: 14 },
  ghostLine: { width: 210, height: 18, borderRadius: 9, backgroundColor: PLAYER.fill },
  ghostTitle: { width: 300, height: 24, borderRadius: 12 },
});
