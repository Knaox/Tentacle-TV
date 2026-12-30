import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { SvgXml } from "react-native-svg";
import { STATE_MASCOT, STATE_MASCOT_BOX, STATE_MASCOT_SAD } from "./stateMascot.generated";

/**
 * LA MASCOTTE EN PIED, à droite d'une page d'état ou de saisie : plus grande
 * que l'écran, elle en sort par le bas. `crying` : la moue et sa larme, pour
 * une panne. Le dessin vient de `brand/` (`screen_mascot.py`), rogné à ce qui
 * s'en voit : la vue n'a que la taille de la mascotte.
 */

/** Le côté du logo entier, tel qu'il serait posé ; et le haut de ce carré. */
const SIDE = 1180;
const TOP = 80;
const UNIT = SIDE / 240;
const WIDTH = STATE_MASCOT_BOX.width * UNIT;
const HEIGHT = STATE_MASCOT_BOX.height * UNIT;

export const StateMascot = memo(function StateMascot({ center, crying = false }: {
  /** L'abscisse de son axe. */
  center: number;
  crying?: boolean;
}) {
  return (
    <View pointerEvents="none" style={[styles.mark, { left: center - SIDE / 2 + STATE_MASCOT_BOX.x * UNIT }]}>
      <SvgXml xml={crying ? STATE_MASCOT_SAD : STATE_MASCOT} width={WIDTH} height={HEIGHT} />
    </View>
  );
});

const styles = StyleSheet.create({
  mark: { position: "absolute", top: TOP + STATE_MASCOT_BOX.y * UNIT, width: WIDTH, height: HEIGHT },
});
