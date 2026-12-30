import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useExit } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { SIDE_PANEL_INNER, SidePanel } from "../../panel/SidePanel";
import { focusScale } from "../../render/focusScale";
import { skinOfPalette } from "../../skin/artworkSkin";
import { RatingPanel } from "./RatingPanel";
import { SheetHeader } from "./SheetHeader";
import { SheetPictos } from "./SheetPictos";
import type { SheetActionKind, SheetActionModel, SheetHeaderModel, SheetRatingModel } from "./sheetTypes";

export type { SheetActionKind, SheetActionModel, SheetHeaderModel, SheetRatingModel } from "./sheetTypes";

/**
 * Le GRAND PANNEAU d'une carte — l'appui maintenu (OK tenu), sur toutes les
 * cartes : le VOLET de droite (`SidePanel`, artefact « Mue TV », `panneau`),
 * dans la couleur du titre. Rien ne se fait sur la carte elle-même, tout est
 * ici, dans cet ordre :
 *   • l'en-tête : la croix, l'image de la carte, son titre ;
 *   • la note : sa valeur et les étoiles en grand, puis l'ÉCHELLE HORIZONTALE
 *     (`RatingPanel`, `RatingRuler`) — GAUCHE / DROITE, la valeur visée au
 *     centre, « Retirer la note » au bout ;
 *   • les gestes (`SheetPictos`), dans l'ordre du modèle partagé : la lecture
 *     (ou « Demander ») au dégradé, Ma liste → favori → vu, puis les extras.
 *     Sur UNE ligne, comme avant le volet : GAUCHE / DROITE y passent d'un
 *     geste à l'autre, HAUT revient à l'échelle.
 *
 * Vue pure. Contrat — tout arrive résolu :
 * - `actions` : `sheetRows` (branchement) — le modèle partagé,
 *   « Plus d'infos », « Toutes les plateformes » ; libellés par `t`, `detail`
 *   par `useCardSheetPlay`. Vide : le panneau réduit à la note — le bouton
 *   « Noter » de la fiche ;
 * - `rating` : quand `overlay.rate` ; `pending` tant que la note ou sa cible
 *   se résolvent ;
 * - `onAction` : la lecture, les bascules (le panneau reste ouvert, libellés
 *   et glyphes basculent sous les yeux), la fiche, le refus, la demande ;
 *   `onRate(note | null)` : 1 à 10, ou retirer la note.
 *
 * Le contenu occupe TOUTE la hauteur du volet, ses blocs à écarts égaux : pas
 * de bas vide, où l'on chercherait d'autres lignes.
 *
 * Mouvement : le volet glisse depuis la droite sous son voile (`SidePanel`) ;
 * `closing` joue la sortie, plus brève, puis `onClosed` : c'est alors
 * seulement que le câblage retire la `Modal`, présentée sans animation système.
 *
 * Focus (câblage, règles de tv-core `cards/`) : ENTRÉE sur l'échelle, à la
 * note posée, sinon à 5/10 (`RATING_ENTRY`) — sans échelle, sur le premier
 * geste ; le focus est piégé dans le panneau ; Menu ferme. HAUT depuis
 * l'échelle atteint la croix, BAS l'en ramène au cran retenu. Le panneau
 * s'ouvre sous un OK encore enfoncé : la garde anti-clic fantôme couvre
 * l'échelle, les gestes et la croix.
 * Clés : `sheet:header` et `sheet:close` ; `sheet:scale` et
 * `sheet:scale:<1…10|remove>` ; `sheet:actions` et `sheet:action:<kind>`.
 * Les trois groupes couvrent la largeur du volet.
 */

export interface ActionSheetViewProps {
  header: SheetHeaderModel;
  actions: SheetActionModel[];
  rating?: SheetRatingModel | null;
  onAction?: (kind: SheetActionKind) => void;
  /** 1 à 10, ou `null` : retirer la note. */
  onRate?: (score: number | null) => void;
  onClose?: () => void;
  /** Le panneau se retire : sa sortie se joue, puis `onClosed`. */
  closing?: boolean;
  onClosed?: () => void;
}

/** Ce que le volet parcourt en se retirant : à peine sur Android TV. */
const SLIDE_OUT = focusScale(2) > 1 ? 160 : 40;

export const ActionSheetView = memo(function ActionSheetView({
  header,
  actions,
  rating,
  onAction,
  onRate,
  onClose,
  closing = false,
  onClosed,
}: ActionSheetViewProps) {
  const { progress } = useExit(!closing, "panel", onClosed);
  // Jamais tout à fait 0 : tvOS tiendrait pour cachés ses focalisables (`SWAP_FLOOR`).
  const leave = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, progress.value), transform: [{ translateX: SLIDE_OUT * (1 - progress.value) }] }));
  return (
    // `box-none`, jamais `none` : sur tvOS, un parent qui refuse les
    // interactions rend ses enfants infocalisables.
    <Animated.View pointerEvents="box-none" style={[StyleSheet.absoluteFill, leave]}>
      <SidePanel skin={header.palette ? skinOfPalette(header.palette) : undefined} header={<SheetHeader header={header} onClose={onClose} />}>
        <View style={styles.stack}>
          {rating ? <RatingPanel rating={rating} width={SIDE_PANEL_INNER} onRate={onRate} /> : null}
          {actions.length ? <SheetPictos actions={actions} onAction={onAction} /> : null}
        </View>
      </SidePanel>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  stack: { flex: 1, justifyContent: "space-evenly" },
});
