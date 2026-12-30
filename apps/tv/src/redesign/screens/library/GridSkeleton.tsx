import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { useSkin } from "../../skin/SkinProvider";
import { GRID_GAP, lineHeight, posterWidth } from "./gridGeometry";
import { useGridColumns } from "./PosterGrid";

/**
 * Le chargement d'une grille : des affiches fantômes à la géométrie EXACTE de
 * la vraie grille, pour que rien ne saute à l'arrivée des titres. Statique :
 * aucune lueur qui boucle — une animation infinie coûte à chaque image pour ne
 * rien dire de plus.
 */
export const GridSkeleton = memo(function GridSkeleton({ columns: forcedColumns, rows = 3 }: { columns?: number; rows?: number }) {
  const columns = useGridColumns(forcedColumns);
  const width = posterWidth(columns);
  const { fill } = useSkin();
  const poster = { width, height: lineHeight(width), borderRadius: useCardMetrics().poster.radius, backgroundColor: fill };
  return (
    <View style={styles.grid}>
      {Array.from({ length: rows }, (_, row) => (
        <View key={row} style={styles.row}>
          {Array.from({ length: columns }, (__, col) => <View key={col} style={poster} />)}
        </View>
      ))}
    </View>
  );
});

const styles = StyleSheet.create({
  grid: { gap: GRID_GAP },
  row: { flexDirection: "row", gap: GRID_GAP },
});
