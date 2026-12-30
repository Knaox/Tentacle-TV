import { memo, useCallback, useEffect, useMemo, useState } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { RATING_SCORES, RULER_REMOVE_INDEX, SHEET_SCALE_GROUP, rulerCenterIndex, scaleFocusKey, type RulerAim } from "@tentacle-tv/tv-core";
import { FocusGroup } from "../../focus/FocusGroup";
import { motionTo } from "../../motion/motion";
import { RULER_CELL, RulerCell } from "./RulerCell";

/**
 * L'ÉCHELLE HORIZONTALE de la note (artefact « Mue TV », `.ruler`) : GAUCHE /
 * DROITE font défiler les valeurs du bureau, 1 à 10, la valeur visée toujours
 * au CENTRE ; au bout, « Retirer la note », toujours là. OK note.
 *
 * Vue pure. `aim` : ce que vise le focus ; sans focus dans l'échelle, elle se
 * centre sur la note posée, sinon sur 5 (tv-core `cards/ratingRuler`). Seul
 * `transform` s'anime : la règle glisse d'un bloc, aucun cran ne se redessine
 * que les deux que le focus quitte et atteint.
 *
 * Focus (câblage) : groupe `sheet:scale`, crans `sheet:scale:<1…10>` et
 * `sheet:scale:remove`. Chaque cran touche ses voisins : GAUCHE / DROITE
 * suivent la géométrie seule.
 */

const STEP = RULER_CELL.size + RULER_CELL.gap;
const HEIGHT = 112;
/** « Retirer la note » avant sa mesure ; la vraie largeur la remplace au premier rendu. */
const REMOVE_WIDTH = 236;

export const RatingRuler = memo(function RatingRuler({ current, pending = false, aim, width, onAim, onRate }: {
  current: number | null;
  pending?: boolean;
  aim: RulerAim | null;
  /** La largeur visible de la règle : le cran visé se pose en son milieu. */
  width: number;
  /** Le focus arrive sur un cran, ou le quitte. */
  onAim: (aim: RulerAim, focused: boolean) => void;
  onRate?: (score: number | null) => void;
}) {
  const { t } = useTranslation();
  const reduced = useReducedMotion();
  const [removeWidth, setRemoveWidth] = useState(REMOVE_WIDTH);
  const center = rulerCenterIndex(aim, current);
  const target = width / 2 - center * STEP - (center === RULER_REMOVE_INDEX ? removeWidth : RULER_CELL.size) / 2;
  const x = useSharedValue(target);
  useEffect(() => {
    x.value = motionTo(target, "page", reduced);
  }, [target, reduced, x]);
  const slide = useAnimatedStyle(() => ({ transform: [{ translateX: x.value }] }));

  // Un gestionnaire par cran, le même d'un rendu à l'autre : les crans sont mémoïsés.
  const cells = useMemo(
    () => RATING_SCORES.map((score) => ({ score, onPress: () => onRate?.(score), onFocusChange: (focused: boolean) => onAim(score, focused) })),
    [onAim, onRate],
  );
  const aimRemove = useCallback((focused: boolean) => onAim("remove", focused), [onAim]);
  const remove = useCallback(() => {
    if (current !== null) onRate?.(null);
  }, [current, onRate]);

  return (
    <FocusGroup focusKey={SHEET_SCALE_GROUP} style={[styles.window, { width }]}>
      <Animated.View style={[styles.strip, slide]}>
        {cells.map(({ score, onPress, onFocusChange }) => (
          <RulerCell
            key={score}
            focusKey={scaleFocusKey(score)}
            text={String(score)}
            label={t("reco:rateAria", { score })}
            disabled={pending}
            onPress={onPress}
            onFocusChange={onFocusChange}
          />
        ))}
        <RulerCell
          focusKey={scaleFocusKey(null)}
          text={t("cards:removeRating")}
          label={t("cards:removeRating")}
          wide
          disabled={pending}
          onPress={remove}
          onFocusChange={aimRemove}
          onWidth={setRemoveWidth}
        />
      </Animated.View>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  // La fenêtre de la règle : ce qui en sort est rogné, sans arrondi.
  window: { height: HEIGHT, overflow: "hidden" },
  strip: { flexDirection: "row", gap: RULER_CELL.gap, alignSelf: "flex-start" },
});
