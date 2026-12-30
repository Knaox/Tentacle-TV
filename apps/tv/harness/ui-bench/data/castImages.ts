import { Image, type ImageSourcePropType } from "react-native";

/**
 * Les portraits du banc : des personnages de la troupe (`brand/avatars`), tels
 * que le serveur les sert — le banc n'a ni serveur ni compte à photographier.
 */
const CAST: Record<string, number> = {
  huit: require("../../../../web/public/avatars/huit.webp"),
  bulle: require("../../../../web/public/avatars/bulle.webp"),
  licorne: require("../../../../web/public/avatars/licorne.webp"),
  goupil: require("../../../../web/public/avatars/goupil.webp"),
  minuit: require("../../../../web/public/avatars/minuit.webp"),
  plaid: require("../../../../web/public/avatars/plaid.webp"),
};

export type CastId = "huit" | "bulle" | "licorne" | "goupil" | "minuit" | "plaid";

export const castUri = (id: CastId): string => Image.resolveAssetSource(CAST[id]).uri;

/** L'image d'un personnage ; ceux que le banc n'embarque pas en prennent une autre, toujours la même. */
export function castSource(id: string, index: number): ImageSourcePropType {
  const ids = Object.keys(CAST);
  return CAST[id] ?? CAST[ids[index % ids.length]];
}
