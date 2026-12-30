import { memo } from "react";
import { StyleSheet, Text } from "react-native";
import { MetaLine } from "../../hero/MetaLine";
import { Rise, RiseGroup } from "../../motion/rise";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { useWallTold, type WallToldSource } from "./wallTold";

/**
 * Ce que l'on vise se lit en haut, toujours au même endroit (artefact « Mue
 * TV », `tell`) : le titre, sa ligne d'infos, une ligne de son résumé. Les
 * affiches, elles, n'ont pas de légende.
 *
 * Seul ce composant se redessine à un pas du focus. Sur Apple TV, les trois
 * lignes montent de 12 points l'une après l'autre ; ailleurs, elles se
 * remplacent.
 */
export const WallTell = memo(function WallTell({ source }: { source: WallToldSource }) {
  const told = useWallTold(source);
  const { ink, ink2 } = useSkin();
  if (!told) return null;
  return (
    <RiseGroup delayMs={0} dy={12} stepMs={24} trigger={told.id}>
      <Rise index={0} style={styles.title}>
        <Text style={[text.d1, { color: ink }]} numberOfLines={1}>{told.title}</Text>
      </Rise>
      <Rise index={1} style={styles.meta}>
        <MetaLine items={told.meta} singleLine />
      </Rise>
      <Rise index={2}>
        <Text style={[text.body, { color: ink2 }]} numberOfLines={1}>{told.overview ?? " "}</Text>
      </Rise>
    </RiseGroup>
  );
});

const styles = StyleSheet.create({
  title: { paddingBottom: 6 },
  // Sa hauteur ne dépend pas de ce qu'elle porte : la ligne du résumé ne bouge jamais.
  meta: { height: 40, marginTop: 11, marginBottom: 10, justifyContent: "center" },
});
