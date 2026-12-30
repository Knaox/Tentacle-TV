import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { OPEN_ROW } from "@tentacle-tv/tv-core";
import { useOpenCardMetrics } from "../../openRow/OpenCardPage";
import { useSkin } from "../../skin/SkinProvider";

/**
 * Le premier chargement d'une page EN RANGÉES (une bibliothèque, Ma liste, Mes
 * favoris) : deux rangées fantômes aux cotes exactes des vraies, titre
 * compris, pour que rien ne saute à l'arrivée des titres. Statique : aucune
 * lueur qui boucle.
 */
const ROWS = [260, 200] as const;
const POSTERS = [0, 1, 2, 3, 4, 5, 6] as const;
const TITLE_HEIGHT = 36;

export const RowsSkeleton = memo(function RowsSkeleton() {
  const { fill } = useSkin();
  const metrics = useOpenCardMetrics();
  const poster = { width: metrics.posterWidth, height: metrics.height, borderRadius: metrics.posterRadius, backgroundColor: fill };
  return (
    <>
      {ROWS.map((width) => (
        <View key={width} style={{ height: metrics.rowHeight }}>
          <View style={styles.heading}>
            <View style={[styles.title, { width, backgroundColor: fill }]} />
          </View>
          <View style={[styles.row, { gap: metrics.gap }]}>
            {POSTERS.map((i) => <View key={i} style={poster} />)}
          </View>
        </View>
      ))}
    </>
  );
});

const styles = StyleSheet.create({
  heading: { height: OPEN_ROW.titleHeight, paddingTop: 7 },
  title: { height: TITLE_HEIGHT, borderRadius: 12 },
  row: { flexDirection: "row" },
});
