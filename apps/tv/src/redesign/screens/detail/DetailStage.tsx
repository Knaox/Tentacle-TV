import { createContext, memo, useCallback, useContext, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { DETAIL_ANCHOR_TOP, openStageRect } from "@tentacle-tv/tv-core";
import { PreviewZoneScope, PreviewZoneSlot } from "../../cards/trailerPreviewPort";
import { useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { LIFT } from "../../openRow/openMotion";
import { PageSectionsProvider, useSectionFocus } from "../../openRow/pageSections";

/**
 * La SCÈNE d'une page à cartes qui s'ouvrent dont les rangées ne se posent pas
 * toutes au même endroit — une fiche (sous le générique, ou en haut), une
 * personne (sous son nom) : le lecteur unique des bandes-annonces, posé
 * DERRIÈRE la page, au rectangle de la carte ouverte. La rangée qui prend le
 * focus dit où elle est (`useStageTop`) ; seul le cadre du lecteur se redessine.
 *
 * Une carte ouverte le reste tant qu'aucun autre élément de la PAGE ne prend le
 * focus (`PageSectionsProvider`) : tout élément d'une page à cartes le dit
 * (`usePageFocus`), la barre et les volets non.
 */
const StageTopContext = createContext<(rowTop: number) => void>(() => undefined);

/** À appeler quand une carte de la rangée prend le focus : le haut de la rangée à l'écran. */
export function useStageTop(): (rowTop: number) => void {
  return useContext(StageTopContext);
}

/** La rangée d'un élément, quand elle suit le focus elle aussi (`EpisodeSlots`) : elle l'apprend par lui. */
const RowFocusContext = createContext<(() => void) | null>(null);
export const RowFocusProvider = RowFocusContext.Provider;

/** L'`onFocusChange` d'un élément de la page, autre qu'une carte qui s'ouvre : il prend le focus, la carte ouverte se ferme. */
export function usePageFocus(): (focused: boolean) => void {
  const focus = useSectionFocus(undefined);
  const row = useContext(RowFocusContext);
  return useCallback(
    (focused: boolean) => {
      if (!focused) return;
      focus("");
      row?.();
    },
    [focus, row],
  );
}

export const DetailStage = memo(function DetailStage({ children }: { children: ReactNode }) {
  const metrics = useOpenCardMetrics();
  const [rowTop, setRowTop] = useState<number>(DETAIL_ANCHOR_TOP);
  const stage = useMemo(() => ({ card: openStageRect(metrics, TV_STAGE.contentLeft, rowTop, LIFT) }), [metrics, rowTop]);
  return (
    <StageTopContext.Provider value={setRowTop}>
      <PreviewZoneScope>
        <PageSectionsProvider>
          <View style={styles.page} pointerEvents="box-none">
            <View style={StyleSheet.absoluteFill} pointerEvents="none">
              <PreviewZoneSlot stage={stage} />
            </View>
            {children}
          </View>
        </PageSectionsProvider>
      </PreviewZoneScope>
    </StageTopContext.Provider>
  );
});

const styles = StyleSheet.create({ page: { flex: 1 } });
