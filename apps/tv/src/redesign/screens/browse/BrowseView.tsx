import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import { useAmbientOf, type AmbientSource } from "../../background/ambientSource";
import { BrandMark } from "../../brand/BrandMark";
import type { CardModel } from "../../cards/cardTypes";
import type { ArtworkPalette } from "../../color/artworkPalette";
import { BACK_BUTTON_SIZE, BACK_TOP, BackButton } from "../../controls/BackButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { GridSkeleton } from "../library/GridSkeleton";
import { PosterGrid, useGridColumns } from "../library/PosterGrid";
import { StatusPanel, type StatusPanelProps } from "../shared/StatusPanel";
import { BrowseHeader, type BrowseKind } from "./BrowseHeader";

/**
 * Parcourir : la filmographie d'une personne, un genre ou un studio, DANS la
 * bibliothèque — une étagère, pas un catalogue. En tête, la croix Retour, le
 * nom en géant (avec son portrait, pour une personne) et « N titres ·
 * ordre » ; puis la grille d'affiches. Le fond prend la lumière de l'affiche
 * focalisée ; la navigation garde « Rechercher » allumé (on vient de là).
 *
 * Contrat — tout arrive résolu :
 * - `useSearchBrowse(target, 120)` (`/api/search/person|genre|studio`) :
 *   `data.items` → `cards`, `data.total` → `meta`, `data.person` → portrait
 *   et initiales (`initials`), `isError` → `status`, pas encore de `data` →
 *   `loading` ; zéro titre → `empty` ;
 * - `personMeta` / `search:countTitles` et `search:sortedByYear` |
 *   `sortedByRating` pour `meta` ; `useCardMarkers`, `paletteFromBlurHash` ;
 * - `onBack` : `navigation.goBack()` (comme Retour et Menu), `onPressCard`
 *   vers la fiche, `onLongPressCard` vers la feuille (`useTVCardActions`).
 * L'arrivée du focus sur la première affiche reste à l'intégration.
 */

export interface BrowseViewProps {
  nav: NavRailProps;
  kind: BrowseKind;
  /** FILMOGRAPHIE, GENRE, STUDIO. */
  kicker: string;
  name: string;
  /** « 4 titres · Du plus récent au plus ancien ». */
  meta?: string;
  portraitUri?: string;
  initials?: string;
  cards: CardModel[];
  palette: ArtworkPalette;
  /** La lumière de l'affiche focalisée (`ambientSource`) : la vue la suit, l'écran câblé ne se redessine pas. */
  ambient?: AmbientSource;
  /** Colonnes de la grille ; absentes : celles de la taille des cartes réglée (`useCardMetrics`). */
  columns?: number;
  loading?: boolean;
  /** Rien de cette personne, ce genre, ce studio dans la bibliothèque : la phrase
   *  sous le nom, la mascotte à droite — la croix Retour, au même endroit, reste
   *  la sortie ; le vide n'en ajoute pas une deuxième. */
  empty?: { title: string; message?: string } | null;
  /** Erreur de chargement : le panneau remplace l'en-tête et la grille ; la
   *  croix reste à sa place, dans une bande à elle (groupe `browse:header`). */
  status?: StatusPanelProps | null;
  onBack?: () => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
}

/** La mascotte d'une page vide, à la place de celle des pages d'état (`StatePage`). */
const MARK = { size: 1180, left: 827, top: 80 } as const;

export const BrowseView = memo(function BrowseView(props: BrowseViewProps) {
  const { nav, cards, loading, empty, status } = props;
  const columns = useGridColumns(props.columns);
  const palette = useAmbientOf(props.ambient, props.palette);
  const header = (
    <BrowseHeader
      kind={props.kind}
      kicker={props.kicker}
      name={props.name}
      meta={empty ? [empty.title, empty.message].filter(Boolean).join(" ") : loading ? undefined : props.meta}
      narrow={!!empty}
      portraitUri={props.portraitUri}
      initials={props.initials}
      onBack={props.onBack}
    />
  );
  return (
    <View style={styles.root}>
      <AmbientBackdrop palette={palette} />
      {empty && !status ? (
        <View style={styles.mark} pointerEvents="none">
          <BrandMark size={MARK.size} />
        </View>
      ) : null}
      {status ? (
        <>
          <StatusPanel {...status} />
          <FocusGroup focusKey="browse:header" style={styles.backBar}>
            <BackButton focusKey="browse:back" onPress={props.onBack} />
          </FocusGroup>
        </>
      ) : (
        <PosterGrid
          cards={loading ? [] : cards}
          columns={columns}
          header={header}
          empty={loading ? <GridSkeleton columns={columns} rows={2} /> : null}
          onPressCard={props.onPressCard}
          onLongPressCard={props.onLongPressCard}
          onFocusCard={props.onFocusCard}
        />
      )}
      <NavRail {...nav} />
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1, overflow: "hidden" },
  mark: { position: "absolute", left: MARK.left, top: MARK.top, width: MARK.size, height: MARK.size },
  // La place de la croix dans l'en-tête, sur toute la largeur du contenu : HAUT
  // depuis le panneau y monte.
  backBar: {
    position: "absolute",
    top: 0,
    left: TV_STAGE.contentLeft,
    right: 0,
    height: BACK_TOP + BACK_BUTTON_SIZE,
    paddingTop: BACK_TOP,
    flexDirection: "row",
    alignItems: "flex-start",
  },
});
