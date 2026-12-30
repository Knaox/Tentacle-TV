import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FAMILY_PIN_LENGTH } from "@tentacle-tv/shared";
import { PIN_DIGITS, PIN_ERASE_KEY, PIN_PAD_GROUP, pinDigitKey } from "@tentacle-tv/tv-core";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { FocusSection } from "../../focus/FocusSection";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon, type IconName } from "../../icons/Icon";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, fonts, text } from "../../theme/tokens";
import { DUO_WIDTH, DuoStage } from "./DuoStage";
import type { PinPadModel } from "./profilesTypes";

/**
 * Le pavé du code PIN : à qui, quatre points, et les touches RONDES d'un
 * téléphone, trois par ligne, ⌫ au bout ; le portrait du profil tient la
 * droite de l'écran. OK tape ; le quatrième chiffre part au serveur ; la TV ne
 * juge rien. Bloqué, les touches s'éteignent et la ligne dit l'heure de
 * reprise ; seule la croix reste.
 *
 * Clés : `pin:digit:<0-9>`, `pin:erase` ; groupe `pin:pad` — une seule section,
 * ses lignes comprises (tv-core `focus/sections`, `inLineWithin`).
 */
export const PinPad = memo(function PinPad({ pad, onDigit, onErase }: {
  pad: PinPadModel;
  onDigit?: (digit: string) => void;
  onErase?: () => void;
}) {
  const { t } = useTranslation("familyTv");
  const skin = useSkin();
  const { profile } = pad;
  const silent = pad.phase === "locked";
  const tone = pad.phase === "wrong" || pad.phase === "locked" ? colors.warningFg : skin.ink2;
  const zero = PIN_DIGITS[PIN_DIGITS.length - 1];
  const key = (digit: string) => (
    <PinKey
      key={digit}
      focusKey={pinDigitKey(digit)}
      label={digit}
      accessibilityLabel={t("pin.digit", { digit })}
      disabled={silent}
      onPress={onDigit ? () => onDigit(digit) : undefined}
    />
  );
  return (
    <DuoStage subject={{ id: profile.id || profile.name, name: profile.name, color: profile.color, uri: profile.avatarUri }}>
      <DisplayTitle max={116} width={DUO_WIDTH} lines={1}>{pad.title}</DisplayTitle>
      <Text style={styles.prompt} numberOfLines={2}>{pad.hint ?? t("pin.prompt")}</Text>
      <View style={styles.state}>
        <View style={styles.dots} accessibilityLabel={`${pad.typed} / ${FAMILY_PIN_LENGTH}`}>
          {Array.from({ length: FAMILY_PIN_LENGTH }, (_, index) => (
            <View key={index} style={index < pad.typed ? [styles.dot, { backgroundColor: skin.key }] : [styles.dot, styles.hollow, { borderColor: skin.ink3 }]} />
          ))}
        </View>
        {pad.phase === "checking" ? <ActivitySpinner color={skin.ink2} /> : null}
        <Text style={[styles.message, { color: tone }]} numberOfLines={2}>{pad.phase === "checking" ? t("pin.checking") : (pad.message ?? "")}</Text>
      </View>
      <FocusSection focusKey={PIN_PAD_GROUP} style={styles.keys}>
        {PIN_DIGITS.filter((digit) => digit !== zero).map(key)}
        <View style={styles.key} />
        {key(zero)}
        <PinKey focusKey={PIN_ERASE_KEY} icon="backspace" accessibilityLabel={t("pin.erase")} disabled={silent} onPress={onErase} />
      </FocusSection>
    </DuoStage>
  );
});

const KEY = 112;
const KEY_GAP = 18;
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

const PinKey = memo(function PinKey({ focusKey, label, icon, accessibilityLabel, disabled, onPress }: {
  focusKey: string;
  label?: string;
  icon?: IconName;
  accessibilityLabel: string;
  disabled: boolean;
  onPress?: () => void;
}) {
  return (
    <FocusTarget focusKey={focusKey} onPress={onPress} disabled={disabled} accessibilityLabel={accessibilityLabel}>
      {(focused) => <KeyBody label={label} icon={icon} focused={focused} disabled={disabled} />}
    </FocusTarget>
  );
});

function KeyBody({ label, icon, focused, disabled }: { label?: string; icon?: IconName; focused: boolean; disabled: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  const color = focused ? FOCUS_INK : skin.ink;
  return (
    <Animated.View style={[styles.key, { backgroundColor: focused ? FOCUS_WHITE : skin.fill }, disabled ? styles.off : null, lift]}>
      {icon ? <Icon name={icon} size={44} color={color} /> : <Text style={[styles.label, { color }]}>{label}</Text>}
    </Animated.View>
  );
}

const DOT = 26;

const styles = StyleSheet.create({
  prompt: { ...text.body, marginTop: 14 },
  state: { flexDirection: "row", alignItems: "center", gap: 30, height: 84, marginTop: 18, marginBottom: 14 },
  dots: { flexDirection: "row", gap: DOT },
  dot: { width: DOT, height: DOT, borderRadius: DOT / 2 },
  hollow: { borderWidth: 3 },
  message: { ...fonts.semibold, flex: 1, fontSize: 28, lineHeight: 36 },
  keys: { flexDirection: "row", flexWrap: "wrap", gap: KEY_GAP, width: 3 * KEY + 2 * KEY_GAP },
  key: { width: KEY, height: KEY, borderRadius: KEY / 2, alignItems: "center", justifyContent: "center" },
  off: { opacity: 0.35 },
  label: { ...fonts.displayMid, fontSize: 46, lineHeight: 56, textAlign: "center" },
});
