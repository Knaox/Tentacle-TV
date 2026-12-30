import { StyleSheet } from "react-native";
import { fonts } from "../theme/tokens";

/** Les textes de la barre, en un seul endroit. */
export const navText = StyleSheet.create({
  /** Le libellé d'une entrée, dans tous ses états : la graisse ne change pas au focus. */
  label: { ...fonts.semibold, fontSize: 28, lineHeight: 36 },
  /** Le nom du compte. */
  account: { ...fonts.extrabold, fontSize: 28, lineHeight: 31 },
  /** La seconde ligne du compte (« Réglages »). */
  caption: { ...fonts.medium, fontSize: 22, lineHeight: 40 },
  /** L'intitulé d'un groupe d'entrées (« Bibliothèques »). */
  section: { ...fonts.semibold, fontSize: 22, lineHeight: 31 },
  /** Ce qu'il y a derrière une entrée (« +3 »). */
  badge: { ...fonts.extrabold, fontSize: 21, lineHeight: 30 },
});
