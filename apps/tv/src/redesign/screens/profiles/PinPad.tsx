import { memo, useMemo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import Svg, { Path } from "react-native-svg";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FAMILY_PIN_LENGTH } from "@tentacle-tv/shared";
import { PIN_DIGITS, PIN_ERASE_KEY, PIN_PAD_GROUP, pinDigitKey } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusSection } from "../../focus/FocusSection";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon } from "../../icons/Icon";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, fonts } from "../../theme/tokens";
import { raised } from "../shared/typeset";
import { DUO_WIDTH, DuoStage } from "./DuoStage";
import { PIN_DIGIT, PIN_DIGITS_ART } from "./pinDigits.generated";
import type { PinPadModel } from "./profilesTypes";

/**
 * Le pavé du code PIN : à qui, quatre points, et les touches RONDES d'un
 * téléphone, trois par ligne, ⌫ au bout ; le portrait du profil tient la
 * droite de l'écran. OK tape ; le quatrième chiffre part au serveur ; la TV ne
 * juge rien. La phrase sous le titre dit ce qu'on attend, puis ce qui s'est
 * passé (un code faux, la vérification).
 *
 * Bloqué, il n'y a rien à taper : une sortie prend la place des touches.
 *
 * Clés : `pin:digit:<0-9>`, `pin:erase` ; groupe `pin:pad` — une seule section,
 * ses lignes comprises (tv-core `focus/sections`, `inLineWithin`) ; `exitKey`.
 */
export const PinPad = memo(function PinPad({ pad, exitKey, onDigit, onErase, onExit }: {
  pad: PinPadModel;
  /** La clé de la sortie d'un pavé bloqué : celle de l'écran qui le montre. */
  exitKey: string;
  onDigit?: (digit: string) => void;
  onErase?: () => void;
  onExit?: () => void;
}) {
  const { t } = useTranslation(["familyTv", "common"]);
  const skin = useSkin();
  const { profile, phase } = pad;
  const trouble = phase === "wrong" || phase === "locked";
  const line = phase === "checking" ? t("familyTv:pin.checking") : (pad.message ?? pad.hint ?? t("familyTv:pin.prompt"));
  const zero = PIN_DIGITS[PIN_DIGITS.length - 1];
  const subject = useMemo(
    () => ({ id: profile.id || profile.name, name: profile.name, color: profile.color, uri: profile.avatarUri }),
    [profile.id, profile.name, profile.color, profile.avatarUri],
  );
  const key = (digit: string) => (
    <PinKey key={digit} focusKey={pinDigitKey(digit)} digit={digit} accessibilityLabel={t("familyTv:pin.digit", { digit })} onPress={onDigit ? () => onDigit(digit) : undefined} />
  );
  return (
    <DuoStage top={110} subject={subject}>
      <DisplayTitle key="title" max={116} width={DUO_WIDTH} lines={1}>{pad.title}</DisplayTitle>
      <Text key="line" style={[styles.line, { color: trouble ? colors.warningFg : skin.ink2 }]} numberOfLines={1} accessibilityLiveRegion="polite">{line}</Text>
      <View key="dots" style={styles.dots} accessibilityLabel={`${pad.typed} / ${FAMILY_PIN_LENGTH}`}>
        {Array.from({ length: FAMILY_PIN_LENGTH }, (_, index) => (
          <View key={index} style={index < pad.typed ? [styles.dot, { backgroundColor: skin.key }] : [styles.dot, styles.hollow, { borderColor: skin.ink3 }]} />
        ))}
      </View>
      {phase === "locked" ? (
        <View key="exit" style={styles.exit}>
          <PillButton variant="primary" label={t("common:back")} focusKey={exitKey} onPress={onExit} />
        </View>
      ) : (
        <FocusSection key="pad" focusKey={PIN_PAD_GROUP} style={styles.keys}>
          {PIN_DIGITS.filter((digit) => digit !== zero).map(key)}
          <View style={styles.key} />
          {key(zero)}
          <PinKey focusKey={PIN_ERASE_KEY} accessibilityLabel={t("familyTv:pin.erase")} onPress={onErase} />
        </FocusSection>
      )}
    </DuoStage>
  );
});

const KEY = 116;
const KEY_GAP = 18;
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

/** Une touche : un chiffre, ou ⌫. */
const PinKey = memo(function PinKey({ focusKey, digit, accessibilityLabel, onPress }: {
  focusKey: string;
  digit?: string;
  accessibilityLabel: string;
  onPress?: () => void;
}) {
  return (
    <FocusTarget focusKey={focusKey} onPress={onPress} accessibilityLabel={accessibilityLabel}>
      {(focused) => <KeyBody digit={digit} focused={focused} />}
    </FocusTarget>
  );
});

function KeyBody({ digit, focused }: { digit?: string; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  const color = focused ? FOCUS_INK : skin.ink;
  return (
    <Animated.View style={[styles.key, { backgroundColor: focused ? FOCUS_WHITE : skin.fill }, lift]}>
      {digit ? <Digit digit={digit} color={color} /> : <Icon name="backspace" size={55.2} color={color} />}
    </Animated.View>
  );
}

/** Un chiffre de 46 points, à la largeur normale de Bricolage (l'app n'en embarque que la condensée). */
const DIGIT_SIZE = 46;
/** Un « 8 » dépasse un peu la ligne, en haut comme en bas. */
const ROUND = 14;

function Digit({ digit, color }: { digit: string; color: string }) {
  const { advance, d } = PIN_DIGITS_ART[digit];
  const unit = DIGIT_SIZE / PIN_DIGIT.em;
  const height = PIN_DIGIT.height + 2 * ROUND;
  return (
    <Svg width={advance * unit} height={height * unit} viewBox={`0 ${-PIN_DIGIT.height - ROUND} ${advance} ${height}`}>
      <Path d={d} fill={color} />
    </Svg>
  );
}

const DOT = 26;

const styles = StyleSheet.create({
  line: raised({ ...fonts.medium, fontSize: 28, lineHeight: 39.76, height: 39.76, marginTop: 14, marginBottom: 36 }),
  dots: { flexDirection: "row", gap: DOT, marginBottom: 46 },
  dot: { width: DOT, height: DOT, borderRadius: DOT / 2, borderCurve: "circular" },
  hollow: { borderWidth: 3 },
  exit: { flexDirection: "row" },
  keys: { flexDirection: "row", flexWrap: "wrap", gap: KEY_GAP, width: 3 * KEY + 2 * KEY_GAP },
  key: { width: KEY, height: KEY, borderRadius: KEY / 2, borderCurve: "circular", alignItems: "center", justifyContent: "center" },
});
