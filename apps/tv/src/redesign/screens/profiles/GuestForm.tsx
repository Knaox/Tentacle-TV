import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import LinearGradient from "react-native-linear-gradient";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FAMILY_GUEST_NAME_MAX, FAMILY_PROFILE_COLORS, type FamilyProfileColor } from "@tentacle-tv/shared";
import { GUEST_ACTIONS_GROUP, GUEST_COLORS_GROUP, GUEST_CREATE_KEY, GUEST_NAME_BAR, GUEST_NAME_KEY, guestColorKey } from "@tentacle-tv/tv-core";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { PillButton } from "../../controls/PillButton";
import { FocusFrame } from "../../focus/FocusFrame";
import { FocusSection } from "../../focus/FocusSection";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon } from "../../icons/Icon";
import { focusScale } from "../../render/focusScale";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, fonts, text } from "../../theme/tokens";
import { PairingField } from "../pairing/PairingField";
import { DUO_WIDTH, DuoStage } from "./DuoStage";
import { profileStops } from "./profileColors";

/**
 * Créer un invité : son prénom au clavier de la TV (OK sur le champ), sa
 * couleur parmi les huit du contrat, et son portrait — son initiale sur sa
 * couleur — qui suit les deux, plein cadre à droite. « Créer le profil »
 * envoie ; le serveur crée le compte (caché, sans mot de passe connu) et
 * nettoie le nom.
 *
 * Clés : `guest:name`, `guest:color:<couleur>`, `guest:create` ; groupes
 * `guest:colors`, `guest:actions` (pleine largeur : BAS depuis toute couleur).
 */
export const GuestForm = memo(function GuestForm({ name, color, creating, error, onName, onColor, onSubmit }: {
  name: string;
  color: FamilyProfileColor;
  creating: boolean;
  error: string | null;
  onName?: (name: string) => void;
  onColor?: (color: FamilyProfileColor) => void;
  onSubmit?: () => void;
}) {
  const { t } = useTranslation("familyTv");
  const shown = name.trim() || t("guest.namePlaceholder");
  return (
    <DuoStage subject={{ id: "guest", name: shown, color }}>
      <DisplayTitle max={116} width={DUO_WIDTH} lines={1}>{t("guest.title")}</DisplayTitle>
      <Text style={styles.explain}>{t("guest.explain")}</Text>
      <FocusSection focusKey={GUEST_NAME_BAR}>
        <PairingField
          focusKey={GUEST_NAME_KEY}
          icon="user"
          label={t("guest.nameLabel")}
          caption
          value={name}
          placeholder={t("guest.namePlaceholder")}
          keyboard={{ returnKeyType: "done", textContentType: "givenName", autoComplete: "off" }}
          onChangeText={(next) => onName?.(next.slice(0, FAMILY_GUEST_NAME_MAX))}
        />
      </FocusSection>
      <Text style={styles.caption}>{t("guest.colorLabel")}</Text>
      <FocusSection focusKey={GUEST_COLORS_GROUP} style={styles.swatches}>
        {FAMILY_PROFILE_COLORS.map((swatch) => (
          <Swatch key={swatch} color={swatch} selected={swatch === color} label={t(`colors.${swatch}`)} onPress={onColor ? () => onColor(swatch) : undefined} />
        ))}
      </FocusSection>
      <FocusSection focusKey={GUEST_ACTIONS_GROUP} style={styles.submit}>
        <PillButton label={creating ? t("guest.creating") : t("guest.create")} icon="check" focusKey={GUEST_CREATE_KEY} onPress={creating ? undefined : onSubmit} />
        {creating ? <ActivitySpinner color={colors.text} /> : null}
      </FocusSection>
      <Text style={styles.error}>{error ?? " "}</Text>
    </DuoStage>
  );
});

const SWATCH = 76;
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

const Swatch = memo(function Swatch({ color, selected, label, onPress }: {
  color: FamilyProfileColor;
  selected: boolean;
  label: string;
  onPress?: () => void;
}) {
  return (
    <FocusTarget focusKey={guestColorKey(color)} onPress={onPress} accessibilityLabel={label}>
      {(focused) => <SwatchBody color={color} selected={selected} focused={focused} />}
    </FocusTarget>
  );
});

/** Une couleur : son dégradé, la coche de celle qui est retenue ; le cadre blanc du focus autour. */
function SwatchBody({ color, selected, focused }: { color: FamilyProfileColor; selected: boolean; focused: boolean }) {
  const p = useFocusProgress(focused);
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: 1 + LIFT * p.value }] }));
  const [from, to] = profileStops(color);
  return (
    <Animated.View style={[styles.swatch, lift]}>
      <LinearGradient colors={[from, to]} start={{ x: 0, y: 0 }} end={{ x: 1, y: 1 }} style={styles.swatchFill}>
        {selected ? <Icon name="check" size={38} color="#fff" /> : null}
      </LinearGradient>
      <FocusFrame radius={SWATCH / 2} progress={p} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  explain: { ...text.body, marginTop: 18, marginBottom: 30, maxWidth: 760 },
  caption: { ...fonts.semibold, fontSize: 23, lineHeight: 31, color: colors.textTertiary, marginTop: 30, marginBottom: 18 },
  swatches: { flexDirection: "row", gap: 28, alignSelf: "stretch" },
  swatch: { width: SWATCH, height: SWATCH },
  swatchFill: { flex: 1, borderRadius: SWATCH / 2, alignItems: "center", justifyContent: "center" },
  // Pleine largeur : BAS depuis la dernière couleur y mène.
  submit: { flexDirection: "row", alignItems: "center", gap: 22, marginTop: 46, alignSelf: "stretch" },
  error: { ...fonts.semibold, fontSize: 26, lineHeight: 34, marginTop: 20, color: colors.warningFg },
});
