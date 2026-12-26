import { memo, useCallback } from "react";
import { StyleSheet, View, type AccessibilityActionEvent } from "react-native";
import { useTranslation } from "react-i18next";
import { Icon, Press } from "@/kit";
import { haptic } from "@/utils/haptics";

interface TenStarsProps {
  /** De 1 à 10 ; `null` : pas encore noté. */
  score: number | null;
  /** `null` : la note touchée une seconde fois s'efface. */
  onRate: (score: number | null) => void;
  /** Le côté d'une étoile. */
  size?: number;
  /** Au centre d'une affiche de fin : sans le retrait qui les aligne sur la marge. */
  centered?: boolean;
}

const ACTIONS = [{ name: "increment" }, { name: "decrement" }];
const STARS = [1, 2, 3, 4, 5] as const;

/**
 * VOTRE NOTE : cinq étoiles, dix niveaux. La moitié gauche d'une étoile vaut un demi-point de moins ; toucher sa note
 * l'efface. VoiceOver la règle en balayant. `RateStars` du kit ne compte que des étoiles entières : une note de 7 posée
 * ailleurs (le bureau, TMDB) ne s'y lirait pas.
 */
export const TenStars = memo(function TenStars({ score, onRate, size = 26, centered }: TenStarsProps) {
  const { t } = useTranslation("titleMobile");
  const value = Math.round(score ?? 0);
  const rate = useCallback((next: number) => { haptic("select"); onRate(next === value || next < 1 ? null : Math.min(10, next)); }, [onRate, value]);
  const nudge = useCallback((event: AccessibilityActionEvent) => {
    rate(value + (event.nativeEvent.actionName === "increment" ? 1 : -1));
  }, [rate, value]);
  return (
    <View
      accessible accessibilityRole="adjustable" accessibilityLabel={t("yourRating")}
      accessibilityValue={{ min: 0, max: 10, now: value, text: value ? t("ratingValue", { score: value }) : t("notRated") }}
      accessibilityActions={ACTIONS} onAccessibilityAction={nudge}
      style={[st.stars, !centered && st.aligned]}
    >
      {STARS.map((star) => {
        const fill = Math.min(2, Math.max(0, value - (star - 1) * 2));
        return (
          <View key={star} style={st.star}>
            <Icon name={fill === 2 ? "star-fill" : "star-regular"} size={size} tone={fill ? "star" : "ink3"} />
            {fill === 1 ? (
              <View style={[st.half, { left: (WIDTH - size) / 2, width: size / 2, height: size, top: (WIDTH - size) / 2 }]}>
                <Icon name="star-fill" size={size} tone="star" />
              </View>
            ) : null}
            <Press pales={false} scale={1} onPress={() => rate(star * 2 - 1)} style={st.left} />
            <Press pales={false} scale={1} onPress={() => rate(star * 2)} style={st.right} />
          </View>
        );
      })}
    </View>
  );
});

const WIDTH = 44;
const st = StyleSheet.create({
  stars: { flexDirection: "row" },
  aligned: { marginRight: -9 },
  star: { width: WIDTH, height: WIDTH, alignItems: "center", justifyContent: "center" },
  half: { position: "absolute", overflow: "hidden" },
  left: { position: "absolute", left: 0, top: 0, bottom: 0, width: WIDTH / 2 },
  right: { position: "absolute", right: 0, top: 0, bottom: 0, width: WIDTH / 2 },
});
