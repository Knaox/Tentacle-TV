import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { EVENING_KEY } from "@tentacle-tv/tv-core";
import { NEUTRAL_PALETTE, type ArtworkPalette } from "../../color/artworkPalette";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { PageBody } from "../../motion/PageBody";
import { Rise, RiseGroup } from "../../motion/rise";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { OpenRowsBody } from "../../openRow/OpenRowsBody";
import { useSectionFocus } from "../../openRow/pageSections";
import { skinOfPalette } from "../../skin/artworkSkin";
import { SkinProvider } from "../../skin/SkinProvider";
import { StatePage } from "../../state/StatePage";
import { Ground } from "../library/Ground";
import { HEADER_RANK } from "../library/FilterBar";
import { FilterSheetLayer, type FilterSheetLayerProps } from "../library/FilterSheetLayer";
import { ROWS_DELAY_MS } from "../library/LibraryView";
import { PageHeading } from "../library/PageHeading";
import { RowsSkeleton } from "../library/RowsSkeleton";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";

/**
 * Ma liste et Mes favoris (artefact « Mue TV », `listp` et `favoris`) : le nom
 * en très grand, une phrase dessous, puis toute la liste en rangées.
 *
 * Ma liste a deux boutons : « Lancer la soirée » — ses titres se lisent à la
 * suite, l'entrée de la page — et « Ranger par ». Mes favoris n'en a pas. Ma
 * liste porte les couleurs du titre qu'elle lirait d'abord (`palette`) ; la
 * barre et le volet restent à Tentacle.
 *
 * Vide, une page d'état (`StatePage`, la mascotte) dit comment la remplir, et
 * offre deux sorties : l'accueil, la recherche.
 *
 * Clés de focus : `pill:evening`, `pill:group` (groupe `filters`, section
 * `filters:pills`, comme une bibliothèque) ; `empty:primary`,
 * `empty:secondary`. Contrat : `redesignWiring/collection/CollectionRedesign`.
 */
export interface CollectionViewProps extends FilterSheetLayerProps {
  nav: NavRailProps;
  title: string;
  /** « 7 titres, 7 h 26. « Lancer la soirée » les lit à la suite. », ou « 4 titres ». */
  note: string;
  /** Les couleurs de la page ; absentes : celles de Tentacle. */
  palette?: ArtworkPalette | null;
  /** Les deux boutons de Ma liste ; absents : Mes favoris. */
  tools?: { evening: string; group: string; groupValue: string } | null;
  rows: ReactNode;
  loading?: boolean;
  empty?: { title: string; message: string; explore: string; find: string } | null;
  /** Erreur de chargement : le panneau remplace la page. */
  status?: StatusPanelProps | null;
  onStartEvening?: () => void;
  onOpenGroup?: () => void;
  onExplore?: () => void;
  onFind?: () => void;
}

const TOOLS_REVEAL: FocusSectionReveal = { mode: "start" };

export const CollectionView = memo(function CollectionView({ nav, title, note, palette, tools, rows, loading = false, empty, status, onStartEvening, onOpenGroup, onExplore, onFind, ...sheets }: CollectionViewProps) {
  // Stable : un en-tête neuf redessinait la page entière.
  const header = useMemo(
    () => (
      <RiseGroup>
        <Rise index={0} style={tools ? undefined : styles.last}><PageHeading title={title} below={note} /></Rise>
        {tools ? <Rise index={1} style={[styles.tools, styles.last]}><Tools {...tools} onStartEvening={onStartEvening} onOpenGroup={onOpenGroup} /></Rise> : null}
      </RiseGroup>
    ),
    [title, note, tools, onStartEvening, onOpenGroup],
  );
  return (
    <View style={styles.root}>
      <SkinProvider skin={skinOfPalette(palette)}>
        <Ground palette={palette ?? NEUTRAL_PALETTE} />
        {status ? (
          <StatusPanel {...status} />
        ) : empty ? (
          <StatePage title={empty.title} note={empty.message}>
            <PillButton label={empty.explore} focusKey="empty:primary" onPress={onExplore} />
            <PillButton icon="search" label={empty.find} focusKey="empty:secondary" onPress={onFind} />
          </StatePage>
        ) : (
          <PageBody pushed={nav.expanded}>
            <OpenRowsBody header={header} empty={loading ? <RowsSkeleton /> : null}><RiseGroup delayMs={ROWS_DELAY_MS}>{rows}</RiseGroup></OpenRowsBody>
          </PageBody>
        )}
      </SkinProvider>
      <NavRail {...nav} />
      <FilterSheetLayer {...sheets} />
    </View>
  );
});

/** « Lancer la soirée », puis « Ranger par ». */
function Tools({ evening, group, groupValue, onStartEvening, onOpenGroup }: NonNullable<CollectionViewProps["tools"]> & Pick<CollectionViewProps, "onStartEvening" | "onOpenGroup">) {
  const onSectionFocus = useSectionFocus(HEADER_RANK);
  const told = (key: string) => (focused: boolean) => { if (focused) onSectionFocus(key); };
  return (
    <FocusGroup focusKey="filters">
      <FocusSection focusKey="filters:pills" reveal={TOOLS_REVEAL} style={styles.line}>
        <PillButton variant="brand" icon="play" label={evening} focusKey={EVENING_KEY} onPress={onStartEvening} onFocusChange={told(EVENING_KEY)} />
        <PillButton icon="layers" label={group} detail={groupValue} focusKey="pill:group" onPress={onOpenGroup} onFocusChange={told("pill:group")} />
      </FocusSection>
    </FocusGroup>
  );
}

const styles = StyleSheet.create({
  root: { flex: 1 },
  tools: { marginTop: 30 },
  // La première rangée, à 58 de ce qui la précède (`OpenRowsBody` en laisse 12).
  last: { marginBottom: 46 },
  line: { flexDirection: "row", gap: 16 },
});
