import { memo } from "react";
import { Image, StyleSheet } from "react-native";
import { AbsentArtwork } from "../cards/AbsentArtwork";
import { CardMarkerLayer } from "../cards/CardMarkerLayer";
import type { CardModel } from "../cards/cardTypes";
import { MissingArt } from "../cards/MediaCard";

/**
 * L'AFFICHE d'une carte de rangée, telle qu'au repos : dans la cible, et
 * — la carte ouverte — sous elle, à la même place. Les deux dessinent la même
 * chose : passer de l'une à l'autre ne se voit pas.
 */
export const OpenPoster = memo(function OpenPoster({ card, width, height, focused }: {
  card: CardModel;
  width: number;
  height: number;
  focused: boolean;
}) {
  const uri = card.posterUri ?? card.landscapeUri;
  if (card.absent) {
    return <AbsentArtwork key={uri} absent={card.absent} uri={uri} title={card.title} year={card.subtitle} width={width} height={height} focused={focused} wordless />;
  }
  return (
    <>
      {uri ? <Image key={uri} source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : <MissingArt title={card.title} />}
      <CardMarkerLayer markers={card.markers} progress={card.progress} />
    </>
  );
});
