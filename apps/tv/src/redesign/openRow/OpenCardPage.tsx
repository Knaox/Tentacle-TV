import { createContext, memo, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { OPEN_PAGE, openCardMetricsOf, openRowStays, openStageRect, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import { TV_STAGE } from "@tentacle-tv/theme";
import { useCardMetrics } from "../cards/cardSizeMode";
import { PreviewZoneScope, PreviewZoneSlot } from "../cards/trailerPreviewPort";
import { LIFT } from "./openMotion";
import { PageSectionsProvider, useSectionRanks } from "./pageSections";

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
 * Une première rangée qui commence sous le nom de la page la laisse en haut
 * (`openRowStays`) : elle dit où elle est (`onFirstRow`), et le lecteur la suit.
 *
 * Tout le cadre est UNE portée d'aperçu (`PreviewZoneScope`) et une suite de
 * sections (`PageSectionsProvider`).
 */
interface OpenPagePlace {
  /** Où la page pose sa rangée focalisée. */
  anchorTop: number;
  /** Le haut de sa première rangée ; `null` : pas encore posée. */
  firstTop: number | null;
  onFirstRow: (top: number) => void;
}

const PlaceContext = createContext<OpenPagePlace>({ anchorTop: OPEN_PAGE.anchorTop, firstTop: null, onFirstRow: () => undefined });

export const OpenCardPage = memo(function OpenCardPage({ anchorTop = OPEN_PAGE.anchorTop, children }: { anchorTop?: number; children: ReactNode }) {
  const [firstTop, setFirstTop] = useState<number | null>(null);
  const place = useMemo<OpenPagePlace>(() => ({ anchorTop, firstTop, onFirstRow: setFirstTop }), [anchorTop, firstTop]);
  return (
    <PlaceContext.Provider value={place}>
      <PreviewZoneScope>
        <PageSectionsProvider>
          <View style={styles.page} pointerEvents="box-none">
            <View style={StyleSheet.absoluteFill} pointerEvents="none">
              <Stage anchorTop={anchorTop} firstTop={openRowStays(firstTop) ? firstTop : null} />
            </View>
            {children}
          </View>
        </PageSectionsProvider>
      </PreviewZoneScope>
    </PlaceContext.Provider>
  );
});

/** Le lecteur, au rectangle de la carte ouverte : à l'ancrage — ou plus bas, tant que la première rangée laisse la page en haut. */
function Stage({ anchorTop, firstTop }: { anchorTop: number; firstTop: number | null }) {
  const metrics = useOpenCardMetrics();
  const ranks = useSectionRanks();
  const [onFirst, setOnFirst] = useState(true);
  useEffect(() => (firstTop === null ? undefined : ranks?.((rank) => setOnFirst(rank <= 0))), [ranks, firstTop]);
  const top = firstTop !== null && onFirst ? firstTop : anchorTop;
  const stage = useMemo(() => ({ card: openStageRect(metrics, TV_STAGE.contentLeft, top, LIFT) }), [metrics, top]);
  return <PreviewZoneSlot stage={stage} />;
}

/** Où la page pose sa rangée focalisée. */
export function useOpenPageAnchor(): number {
  return useContext(PlaceContext).anchorTop;
}

/** La même, et où est sa première rangée. */
export function useOpenPagePlace(): OpenPagePlace {
  return useContext(PlaceContext);
}

/** Les mesures de la carte qui s'ouvre, à la taille réglée — les mêmes sur toutes les pages. */
export function useOpenCardMetrics(): OpenCardMetrics {
  const { size } = useCardMetrics();
  return useMemo(() => openCardMetricsOf(size), [size]);
}

const styles = StyleSheet.create({
  page: { flex: 1 },
});
