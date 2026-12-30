import { createContext, memo, useContext, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { OPEN_PAGE, openCardMetricsOf, openStageRect, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useCardMetrics } from "../cards/cardSizeMode";
import { PreviewZoneScope, PreviewZoneSlot } from "../cards/trailerPreviewPort";
import { LIFT } from "./openMotion";
import { PageSectionsProvider } from "./pageSections";

/**
 * Le cadre d'une page à cartes qui S'OUVRENT (tv-core `cards/openCard.ts`) :
 * l'Accueil, « Pour vous », Ma liste, Mes favoris, les bibliothèques. La page
 * occupe tout l'écran, et son lecteur unique (`PreviewZoneSlot stage`) est posé
 * DERRIÈRE elle, au rectangle de la carte ouverte. Rien ne recouvre une cible.
 *
 * `anchorTop` : où la page pose la rangée focalisée — l'artefact en a deux, l'une
 * pour l'Accueil et « Pour vous », l'autre pour les pages qui commencent par leur
 * nom. Le cadre la donne à ses rangées et à son lecteur.
 *
 * Tout le cadre est UNE portée d'aperçu (`PreviewZoneScope`) et une suite de
 * sections (`PageSectionsProvider`).
 */
const AnchorContext = createContext<number>(OPEN_PAGE.anchorTop);

export const OpenCardPage = memo(function OpenCardPage({ anchorTop = OPEN_PAGE.anchorTop, children }: { anchorTop?: number; children: ReactNode }) {
  const metrics = useOpenCardMetrics();
  const stage = useMemo(() => ({ card: openStageRect(metrics, TV_STAGE.contentLeft, anchorTop, LIFT) }), [metrics, anchorTop]);
  return (
    <AnchorContext.Provider value={anchorTop}>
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
    </AnchorContext.Provider>
  );
});

/** Où la page pose sa rangée focalisée. */
export function useOpenPageAnchor(): number {
  return useContext(AnchorContext);
}

/** Les mesures de la carte qui s'ouvre, à la taille réglée — les mêmes sur toutes les pages. */
export function useOpenCardMetrics(): OpenCardMetrics {
  const { size } = useCardMetrics();
  return useMemo(() => openCardMetricsOf(size), [size]);
}

const styles = StyleSheet.create({
  page: { flex: 1 },
});
