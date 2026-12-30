import { StyleSheet } from "react-native";
import { fonts } from "../theme/tokens";

/**
 * Les textes du rail, en un seul endroit : les entrées les dessinent, la
 * mesure hors écran (`NavTextMeasure`) les mesure avec EXACTEMENT les mêmes
 * styles — la largeur du rail ouvert en dépend.
 */
export const navText = StyleSheet.create({
  /** Le libellé d'une entrée, dans tous ses états : la graisse ne change pas au focus. */
  label: { ...fonts.semibold, fontSize: 28, lineHeight: 36 },
  /** Le nom du compte. */
  account: { ...fonts.bold, fontSize: 28, lineHeight: 32 },
  /** La seconde ligne du compte (« Réglages »). */
  caption: { ...fonts.medium, fontSize: 22, lineHeight: 28 },
  /** L'intitulé d'un groupe d'entrées (« Bibliothèques »). */
  section: { ...fonts.semibold, fontSize: 22, lineHeight: 30 },
  /** Ce qu'il y a derrière une entrée (« +3 »). */
  badge: { ...fonts.extrabold, fontSize: 21, lineHeight: 26 },
  /** Une ligne de la légende du rail ouvert. */
  hint: { ...fonts.medium, fontSize: 24, lineHeight: 32 },
});
