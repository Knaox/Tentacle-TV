import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { MetaLine, type MetaItem } from "../../hero/MetaLine";
import { DETAIL_LEFT } from "./DetailSection";

/**
 * La ligne d'infos de la fiche : les faits, la note, puis la qualité et les
 * langues (`MetaLine`, un élément à la fois), et la note perso (`trailing`).
 *
 * Rien n'y est retiré, et une étiquette ne se retrouve jamais SEULE dessous :
 * - la ligne court jusqu'à la marge droite de l'écran, pas seulement sur la
 *   colonne du titre — à cette hauteur, le voile du pied couvre toute la
 *   largeur de l'image, elle s'y lit ;
 * - quand elle déborde quand même (l'affiche calée à droite, des genres très
 *   longs), ses deux derniers éléments passent à la ligne ENSEMBLE.
 */

const FULL_WIDTH = 1920 - DETAIL_LEFT - TV_STAGE.safe.x;
/** Ce qui ne se sépare pas, au bout de la ligne. */
const TOGETHER = 2;

export const FactsLine = memo(function FactsLine({
  facts,
  maxWidth,
  trailing,
}: {
  facts: MetaItem[];
  /** La colonne, quand une affiche occupe la droite de l'écran ; absente, la ligne va jusqu'à la marge. */
  maxWidth?: number;
  trailing?: ReactNode;
}) {
  const lines = useMemo(() => facts.map((item) => [item]), [facts]);
  const pieces: ReactNode[] = lines.map((items, index) => <MetaLine key={index} items={items} />);
  if (trailing) pieces.push(<View key="trailing">{trailing}</View>);
  return (
    <View style={[styles.line, { width: maxWidth ?? FULL_WIDTH }]}>
      {pieces.slice(0, -TOGETHER)}
      <View style={styles.together}>{pieces.slice(-TOGETHER)}</View>
    </View>
  );
});

const styles = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", flexWrap: "wrap", columnGap: 24, rowGap: 12 },
  together: { flexDirection: "row", alignItems: "center", columnGap: 24 },
});
