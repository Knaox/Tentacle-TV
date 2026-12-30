import { memo, useCallback, useRef } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import { SHEET_CLOSE_KEY } from "@tentacle-tv/tv-core";
import { FocusAnchor } from "../../focus/FocusAnchor";
import { useExit } from "../../motion/useMotion";
import { SIDE_PANEL, SIDE_PANEL_INNER, SidePanel } from "../../panel/SidePanel";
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
 * - `anchored` : ni note ni geste où poser le focus, une ancre invisible ;
 * - `toast` : ce que le dernier geste a fait, le temps de le lire ;
 * - `onAction`, `onRate(note | null)`.
 *
 * Sous l'en-tête, le contenu défile quand il dépasse le volet. De retour sur
 * l'échelle, il revient en haut : rien d'autre n'y ramènerait « Votre note »,
 * que le focus ne peut pas viser.
 *
 * Mouvement : `SidePanel`. Il se retire d'un coup, comme tous les volets
 * (`FadingModal`) : `closing`, puis `onClosed`, où le câblage retire la `Modal`,
 * présentée sans animation système. C'est la page qui joue le retour.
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
  anchored?: boolean;
  toast?: string | null;
  onAction?: (kind: SheetActionKind) => void;
  /** 1 à 10, ou `null` : retirer la note. */
  onRate?: (score: number | null) => void;
  /** Le volet se retire : `onClosed` suit aussitôt. */
  closing?: boolean;
  onClosed?: () => void;
}

export const ActionSheetView = memo(function ActionSheetView({
  header,
  actions,
  rating,
  anchored = false,
  toast = null,
  onAction,
  onRate,
  closing = false,
  onClosed,
}: ActionSheetViewProps) {
  useExit(!closing, 0, onClosed);
  // Les gestes peuvent partir pendant qu'il est ouvert (la demande faite ailleurs) : il garde alors une cible.
  const bare = actions.length === 0 && (!rating || rating.pending === true);
  const scroll = useRef<ScrollView>(null);
  const toTop = useCallback(() => scroll.current?.scrollTo({ y: 0, animated: true }), []);
  return (
    // `box-none`, jamais `none` : sur tvOS, un parent qui refuse les
    // interactions rend ses enfants infocalisables.
    <View pointerEvents="box-none" style={StyleSheet.absoluteFill}>
      <SidePanel skin={header.palette ? skinOfPalette(header.palette) : undefined} header={<SheetHeader header={header} />}>
        <ScrollView ref={scroll} style={styles.scroll} contentContainerStyle={styles.content} showsVerticalScrollIndicator={false}>
          {rating ? <RatingPanel rating={rating} width={SIDE_PANEL_INNER} onRate={onRate} onReached={toTop} /> : null}
          {actions.length > 0 ? <SheetGestures actions={actions} onAction={onAction} /> : null}
        </ScrollView>
      </SidePanel>
      {anchored || bare ? <FocusAnchor focusKey={SHEET_CLOSE_KEY} label={header.title} /> : null}
      <SheetToast text={toast} />
    </View>
  );
});

const styles = StyleSheet.create({
  // Jusqu'au bord bas du volet : la dernière ligne glisse sous sa marge, comme dans l'artefact.
  scroll: { marginBottom: -SIDE_PANEL.padBottom },
  content: { paddingBottom: SIDE_PANEL.padBottom },
});
