import { memo } from "react";
import { AbsentArtwork } from "../cards/AbsentArtwork";
import { CardMarkerLayer } from "../cards/CardMarkerLayer";
import { CardPicture } from "../cards/CardPicture";
import type { CardModel } from "../cards/cardTypes";
import { MissingArt } from "../cards/MediaCard";

/**
 * L'AFFICHE d'une carte de rangée, telle qu'au repos : dans la cible, et
 * — la carte ouverte — sous elle, à la même place. Les deux dessinent la même
 * chose : passer de l'une à l'autre ne se voit pas. `radius` : dans la cible,
 * l'image porte son arrondi elle-même ; la carte ouverte la rogne déjà.
 */
export const OpenPoster = memo(function OpenPoster({ card, width, height, radius, focused }: {
  card: CardModel;
  width: number;
  height: number;
  radius?: number;
  focused: boolean;
}) {
  const uri = card.posterUri ?? card.landscapeUri;
  if (card.absent) {
    return <AbsentArtwork key={uri} absent={card.absent} uri={uri} title={card.title} year={card.subtitle} width={width} height={height} focused={focused} wordless />;
  }
  return (
    <>
      {uri || card.ghost ? <CardPicture uri={uri} radius={radius} /> : <MissingArt title={card.title} />}
      <CardMarkerLayer markers={card.markers} progress={card.progress} />
    </>
  );
});
