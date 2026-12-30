import { memo, useCallback, useRef } from "react";
import { ScrollView, StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useExit } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { SIDE_PANEL, SIDE_PANEL_INNER, SidePanel } from "../../panel/SidePanel";
import { focusScale } from "../../render/focusScale";
import { skinOfPalette } from "../../skin/artworkSkin";
import { RatingPanel } from "./RatingPanel";
import { SheetGestures } from "./SheetGestures";
import { SheetHeader } from "./SheetHeader";
import { SheetToast } from "./SheetToast";
import type { SheetActionKind, SheetActionModel, SheetHeaderModel, SheetRatingModel } from "./sheetTypes";

export type { SheetActionKind, SheetActionModel, SheetHeaderModel, SheetRatingModel } from "./sheetTypes";

/**
 * « MAINTENIR OK » : le volet de droite, dans la couleur du titre (artefact
 * « Mue TV », `panneau`), sur toutes les cartes. Rien ne se fait sur la carte
 * elle-même, tout est ici, dans cet ordre :
 *   • l'affiche, le titre et sa ligne ;
 *   • « Votre note », la valeur en grand, les étoiles, puis l'ÉCHELLE
 *     HORIZONTALE (`RatingPanel`, `RatingRuler`) : GAUCHE / DROITE ;
 *   • les gestes, en LIGNES (`SheetGestures`) : HAUT / BAS vont de l'un à
 *     l'autre, HAUT depuis le premier revient à l'échelle.
 * Ni croix, ni indication : Retour ferme.
 *
 * Vue pure. Contrat, tout arrive résolu :
 * - `actions` : `sheetRows` (branchement). Vide : le volet réduit à la note,
 *   le bouton « Noter » de la fiche ;
 * - `rating` : quand le titre se note ; `pending` tant que la note ou sa cible
 *   se résolvent ;
 * - `closeRow` : ni note ni geste où poser le focus, la ligne « Fermer » ;
 * - `toast` : ce que le dernier geste a fait, le temps de le lire ;
 * - `onAction`, `onRate(note | null)`, `onClose` (« Fermer »).
 *
 * Le contenu défile d'un bloc, en-tête compris, quand il dépasse le volet. De
 * retour sur l'échelle, il revient en haut : rien d'autre n'y ramènerait
 * l'affiche, que le focus ne peut pas viser.
 *
 * Mouvement : `SidePanel` ; `closing` joue la sortie, plus brève, puis
 * `onClosed` : c'est alors seulement que le câblage retire la `Modal`,
 * présentée sans animation système.
 *
 * Focus (câblage, règles de tv-core `cards/`) : ENTRÉE sur l'échelle, à la
 * note posée, sinon à 5/10 ; sans échelle, sur le premier geste. Le volet
 * s'ouvre sous un OK encore enfoncé : la garde anti-clic fantôme couvre ses
 * cibles. Clés : `sheet:scale` et `sheet:scale:<1…10|remove>` ;
 * `sheet:actions` et `sheet:action:<kind>` ; `sheet:close`.
 */

export interface ActionSheetViewProps {
  header: SheetHeaderModel;
  actions: readonly SheetActionModel[];
  rating?: SheetRatingModel | null;
  closeRow?: boolean;
  toast?: string | null;
  onAction?: (kind: SheetActionKind) => void;
  /** 1 à 10, ou `null` : retirer la note. */
  onRate?: (score: number | null) => void;
  onClose?: () => void;
  /** Le volet se retire : sa sortie se joue, puis `onClosed`. */
  closing?: boolean;
  onClosed?: () => void;
}

/** Ce que le volet parcourt en se retirant : à peine sur Android TV. */
const SLIDE_OUT = focusScale(2) > 1 ? 160 : 40;

export const ActionSheetView = memo(function ActionSheetView({
  header,
  actions,
  rating,
  closeRow = false,
  toast = null,
  onAction,
  onRate,
  onClose,
  closing = false,
  onClosed,
}: ActionSheetViewProps) {
  const { progress } = useExit(!closing, "panel", onClosed);
  // Jamais tout à fait 0 : tvOS tiendrait pour cachés ses focalisables (`SWAP_FLOOR`).
  const leave = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, progress.value), transform: [{ translateX: SLIDE_OUT * (1 - progress.value) }] }));
  const scroll = useRef<ScrollView>(null);
  const toTop = useCallback(() => scroll.current?.scrollTo({ y: 0, animated: true }), []);
  return (
    // `box-none`, jamais `none` : sur tvOS, un parent qui refuse les
    // interactions rend ses enfants infocalisables.
    <Animated.View pointerEvents="box-none" style={[StyleSheet.absoluteFill, leave]}>
      <SidePanel skin={header.palette ? skinOfPalette(header.palette) : undefined}>
        <ScrollView ref={scroll} style={styles.scroll} contentContainerStyle={styles.content} showsVerticalScrollIndicator={false}>
          <SheetHeader header={header} />
          {rating ? <RatingPanel rating={rating} width={SIDE_PANEL_INNER} onRate={onRate} onReached={toTop} /> : null}
          {actions.length > 0 || closeRow ? <SheetGestures actions={actions} closeRow={closeRow} onAction={onAction} onClose={onClose} /> : null}
        </ScrollView>
      </SidePanel>
      <SheetToast text={toast} />
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  // Du bord haut au bord bas du volet : ce qui dépasse glisse sous ses marges, comme dans l'artefact.
  scroll: { marginTop: -SIDE_PANEL.padTop, marginBottom: -SIDE_PANEL.padBottom },
  content: { paddingTop: SIDE_PANEL.padTop, paddingBottom: SIDE_PANEL.padBottom },
});
