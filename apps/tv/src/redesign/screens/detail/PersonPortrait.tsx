import { memo, useCallback, useState } from "react";
import { Image, StyleSheet, Text } from "react-native";
import LinearGradient from "react-native-linear-gradient";
import type { ArtworkPalette } from "../../color/artworkPalette";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, white } from "../../theme/tokens";

/**
 * Le visage d'une personne, plein cadre dans son disque : sa photo, sur ses
 * INITIALES. Elles se lisent tant que la photo n'est pas là, et restent si
 * elle ne vient jamais — une adresse ne garantit rien, le serveur peut
 * annoncer une image qu'il n'a plus. Jamais un rond vide, jamais une
 * silhouette. La photo affichée, elles se démontent.
 */
export const PersonPortrait = memo(function PersonPortrait({
  uri,
  initials,
  palette,
}: {
  uri?: string;
  initials: string;
  /** La lumière de la personne (son BlurHash) ; sans elle, la couleur de la page. */
  palette?: ArtworkPalette;
}) {
  const { bg2, bg3 } = useSkin();
  // L'adresse arrivée, pas un simple oui : une autre photo dans le même disque repart de ses initiales.
  const [loadedUri, setLoadedUri] = useState<string | null>(null);
  const onLoad = useCallback(() => setLoadedUri(uri ?? null), [uri]);
  const [a, b] = palette?.glows ?? [bg3, bg2];
  return (
    <>
      {uri && loadedUri === uri ? null : (
        <LinearGradient colors={[a, b]} start={{ x: 0.1, y: 0 }} end={{ x: 0.9, y: 1 }} style={[StyleSheet.absoluteFill, styles.center]}>
          <Text style={styles.initials}>{initials}</Text>
        </LinearGradient>
      )}
      {uri ? <Image source={{ uri }} onLoad={onLoad} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : null}
    </>
  );
});

const styles = StyleSheet.create({
  center: { alignItems: "center", justifyContent: "center" },
  initials: { ...fonts.displayMid, fontSize: 64, color: white(0.92) },
});
