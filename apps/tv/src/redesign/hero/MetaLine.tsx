import { memo, useCallback, useEffect, useRef, useState } from "react";
import { StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import Svg, { Path } from "react-native-svg";
import { STAR_PATH, STAR_VIEWBOX } from "@tentacle-tv/shared";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";

/**
 * La ligne d'infos d'un titre (artefact « Mue TV », `.meta`) : « 2026   16+
 * 2 saisons   Thriller   ★ 7,4   4K ». Un écart entre les éléments, aucun
 * point médian ;
 * - un texte simple ;
 * - `badge` : sur son aplat (classification, 4K, HDR, Atmos, VF…) — des
 *   pastilles de texte, jamais des drapeaux ;
 * - `rating` : l'étoile et la note globale, en pleine encre ;
 * - `accent` : ce qui compte ici, dans la couleur vive (« Reste 42 min »).
 */

export type MetaItem = string | { badge: string; strong?: boolean } | { rating: string } | { accent: string };

export const MetaLine = memo(function MetaLine({ items, size = 28, singleLine = false }: {
  items: MetaItem[];
  size?: number;
  /**
   * Une seule ligne (la scène) : jamais renvoyé à la ligne, et ce qui ne
   * tient pas ENTIER disparaît — un badge n'est jamais coupé en son milieu.
   */
  singleLine?: boolean;
}) {
  const fit = useFit(singleLine);
  return (
    <View style={[styles.row, singleLine && styles.single]} onLayout={fit?.onRowLayout}>
      {items.map((item, index) =>
        // Clé de PLACE : une ligne qui change de titre (la scène, à chaque flèche) met ses
        // textes à jour sur place au lieu de les recréer ; seul un élément qui change de genre se remonte.
        fit ? (
          <View key={index} style={fit.hidden(index) && styles.cut} onLayout={fit.onCellLayout(index)}>
            <Item item={item} size={size} />
          </View>
        ) : (
          <Item key={index} item={item} size={size} />
        ),
      )}
    </View>
  );
});

function Item({ item, size }: { item: MetaItem; size: number }) {
  const skin = useSkin();
  const line = { fontSize: size, lineHeight: Math.round(size * 1.42) };
  if (typeof item === "string") return <Text style={[styles.text, line, { color: skin.ink2 }]}>{item}</Text>;
  if ("accent" in item) return <Text style={[styles.strong, line, { color: skin.key }]}>{item.accent}</Text>;
  if ("badge" in item) {
    const badge = Math.round(size * 0.79);
    return (
      <View style={[styles.badge, { backgroundColor: item.strong ? skin.ink : skin.fill2 }]}>
        <Text style={[styles.strong, { fontSize: badge, lineHeight: Math.round(badge * 1.3), color: item.strong ? skin.bg : skin.ink }]}>{item.badge}</Text>
      </View>
    );
  }
  return (
    <View style={styles.rating}>
      <Svg width={size - 2} height={size - 2} viewBox={STAR_VIEWBOX}>
        <Path d={STAR_PATH} fill={skin.ink} />
      </Svg>
      <Text style={[styles.strong, line, { color: skin.ink }]}>{item.rating}</Text>
    </View>
  );
}

/**
 * Ce qui tient sur la ligne : la largeur de la ligne et le bord droit de chaque
 * élément, mesurés ; un élément qui dépasse est caché (avec son point). La
 * mesure se refait à chaque mise en page — dans la zone d'aperçu, à chaque
 * changement de titre : les bords mesurés s'accumulent et ne font qu'UN rendu
 * par image (jamais un par élément). Un élément pas encore mesuré reste caché
 * (la ligne connue) : rien ne s'allume une image à droite avant d'être caché.
 */
function useFit(on: boolean) {
  const [rowWidth, setRowWidth] = useState<number | null>(null);
  const [rights, setRights] = useState<ReadonlyMap<number, number>>(() => new Map());
  const pending = useRef(new Map<number, number>());
  const frame = useRef<number | null>(null);
  useEffect(() => () => {
    if (frame.current !== null) cancelAnimationFrame(frame.current);
    frame.current = null;
  }, []);
  const flush = useCallback(() => {
    frame.current = null;
    const measured = pending.current;
    pending.current = new Map();
    setRights((before) => {
      let changed = false;
      const next = new Map(before);
      measured.forEach((right, index) => {
        if (next.get(index) === right) return;
        next.set(index, right);
        changed = true;
      });
      return changed ? next : before;
    });
  }, []);
  const handlers = useRef(new Map<number, (event: LayoutChangeEvent) => void>());
  const onRowLayout = useCallback((event: LayoutChangeEvent) => {
    const width = Math.round(event.nativeEvent.layout.width);
    setRowWidth((before) => (before === width ? before : width));
  }, []);
  const onCellLayout = useCallback(
    (index: number) => {
      const known = handlers.current.get(index);
      if (known) return known;
      const handler = (event: LayoutChangeEvent) => {
        const { x, width } = event.nativeEvent.layout;
        pending.current.set(index, Math.ceil(x + width));
        if (frame.current === null) frame.current = requestAnimationFrame(flush);
      };
      handlers.current.set(index, handler);
      return handler;
    },
    [flush],
  );
  if (!on) return null;
  return {
    onRowLayout,
    onCellLayout,
    hidden: (index: number) => {
      if (rowWidth === null) return false;
      const right = rights.get(index);
      return right === undefined || right > rowWidth;
    },
  };
}

const styles = StyleSheet.create({
  row: { flexDirection: "row", alignItems: "center", flexWrap: "wrap", columnGap: 24, rowGap: 12 },
  single: { flexWrap: "nowrap", overflow: "hidden" },
  cut: { opacity: 0 },
  text: { ...fonts.medium },
  strong: { ...fonts.bold },
  badge: { paddingHorizontal: 12, paddingVertical: 4, borderRadius: 9 },
  rating: { flexDirection: "row", alignItems: "center", gap: 8 },
});
