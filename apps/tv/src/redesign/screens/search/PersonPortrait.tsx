import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { RENDER } from "../../render/renderProfile";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";

/**
 * Le portrait rond d'une personne ; ses initiales, en grandes lettres
 * condensées, quand Jellyfin n'a pas de photo. Le cercle se lit comme « une
 * personne » avant même le nom.
 */
export const PersonPortrait = memo(function PersonPortrait({ uri, initials, size }: {
  uri?: string;
  initials: string;
  size: number;
}) {
  const { bg3, ink2 } = useSkin();
  return (
    <View style={[styles.frame, { width: size, height: size, borderRadius: size / 2, backgroundColor: bg3 }]}>
      {uri ? (
        // Android TV (portraits recyclés, `recycleResultCards`) : clée par son
        // adresse, elle ne garde pas le visage précédent le temps que le sien arrive.
        <Image key={RENDER.recycleResultCards ? uri : undefined} source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />
      ) : (
        <Text style={[styles.initials, { fontSize: Math.round(size * 0.42), color: ink2 }]}>{initials}</Text>
      )}
    </View>
  );
});

const styles = StyleSheet.create({
  frame: { overflow: "hidden", alignItems: "center", justifyContent: "center" },
  initials: { ...fonts.display },
});
