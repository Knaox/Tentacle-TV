import { createContext, memo, useContext, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { DETAIL_ANCHOR_TOP, openStageRects } from "@tentacle-tv/tv-core";
import { PreviewZoneScope, PreviewZoneSlot } from "../../cards/trailerPreviewPort";
import { useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { ROW_HEADER_HEIGHT } from "../../rows/RowHeader";

/**
 * La SCÈNE d'une page à cartes qui s'ouvrent dont les rangées ne se posent pas
 * toutes au même endroit — une fiche (sous le générique, ou en haut), une
 * personne (sous son nom) : le lecteur unique des bandes-annonces, posé
 * DERRIÈRE la page, au rectangle de la carte ouverte. La rangée qui prend le
 * focus dit où elle est (`useStageTop`) ; seul le cadre du lecteur se redessine.
 */
const StageTopContext = createContext<(rowTop: number) => void>(() => undefined);

/** À appeler quand une carte de la rangée prend le focus : le haut de la rangée à l'écran. */
export function useStageTop(): (rowTop: number) => void {
  return useContext(StageTopContext);
}

export const DetailStage = memo(function DetailStage({ children }: { children: ReactNode }) {
  const metrics = useOpenCardMetrics();
  const [rowTop, setRowTop] = useState<number>(DETAIL_ANCHOR_TOP);
  const stage = useMemo(
    () => ({ card: { ...openStageRects(metrics, TV_STAGE.contentLeft).card, y: rowTop + ROW_HEADER_HEIGHT } }),
    [metrics, rowTop],
  );
  return (
    <StageTopContext.Provider value={setRowTop}>
      <PreviewZoneScope>
        <View style={styles.page} pointerEvents="box-none">
          <View style={StyleSheet.absoluteFill} pointerEvents="none">
            <PreviewZoneSlot stage={stage} />
          </View>
          {children}
        </View>
      </PreviewZoneScope>
    </StageTopContext.Provider>
  );
});

const styles = StyleSheet.create({ page: { flex: 1 } });
