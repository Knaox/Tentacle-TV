import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";

/** Un titre sans décor : son affiche, floue et plus grande que le cadre. */
export function FilmArt({ poster }: { poster: number }) {
  return <View style={StyleSheet.absoluteFill}><Image source={poster} blurRadius={24} contentFit="cover" accessible={false} style={st.art} /></View>;
}

const st = StyleSheet.create({ art: { position: "absolute", top: -40, left: -40, right: -40, bottom: -40 } });
