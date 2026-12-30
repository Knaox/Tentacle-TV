import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_STAGE } from "@tentacle-tv/theme";
import { FAMILY_GUEST_NAME_MAX, type FamilyProfileColor } from "@tentacle-tv/shared";
import { GUEST_COLORS, GUEST_ACTIONS_GROUP, GUEST_CANCEL_KEY, GUEST_COLORS_GROUP, GUEST_CREATE_KEY, GUEST_NAME_BAR, GUEST_NAME_KEY, guestColorKey } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusSection } from "../../focus/FocusSection";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { Icon } from "../../icons/Icon";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { DisplayTitle } from "../../text/DisplayTitle";
import { PairingField } from "../pairing/PairingField";
import { Caption } from "./Caption";
import { DUO_WIDTH, DuoStage } from "./DuoStage";
import { NoticeLine } from "./NoticeLine";
import { PROFILE_SWATCHES } from "./profileColors";

/**
 * Créer un invité : son prénom au clavier de la TV (OK sur le champ), sa
 * couleur parmi six (tv-core `GUEST_COLORS`), et le personnage qu'il portera,
 * plein cadre à droite — ou, face à un serveur qui n'habille pas les invités,
 * son initiale sur sa couleur, qui suit la saisie. « Créer le profil » envoie ; le serveur crée le compte (caché, sans mot de passe connu) et
 * nettoie le nom. Un refus se lit sous le titre, à la place de l'explication.
 *
 * Clés : `guest:name`, `guest:color:<couleur>`, `guest:create`, `guest:cancel` ;
 * groupes `guest:colors`, `guest:actions` (pleine largeur : BAS depuis toute couleur).
 */
export const GuestForm = memo(function GuestForm({ name, color, portraitUri, creating, error, onName, onColor, onSubmit, onCancel }: {
  name: string;
  color: FamilyProfileColor;
  /** Son personnage ; `null` : il se tire encore, rien ne se peint ; absent : son initiale. */
  portraitUri?: string | null;
  creating: boolean;
  error: string | null;
  onName?: (name: string) => void;
  onColor?: (color: FamilyProfileColor) => void;
  onSubmit?: () => void;
  onCancel?: () => void;
}) {
  const { t } = useTranslation(["familyTv", "common"]);
  const shown = name.trim() || t("familyTv:guest.namePlaceholder");
  return (
    <DuoStage top={170} subject={portraitUri === null ? null : { id: "guest", name: shown, color, uri: portraitUri }}>
      <DisplayTitle max={116} width={DUO_WIDTH} lines={1}>{t("familyTv:guest.title")}</DisplayTitle>
      <NoticeLine notice={error ? { text: error, tone: "error" } : null} idle={t("familyTv:guest.explain")} lines={2} style={styles.explain} />
      <Caption>{t("familyTv:guest.nameLabel")}</Caption>
      <FocusSection focusKey={GUEST_NAME_BAR}>
        <PairingField
          focusKey={GUEST_NAME_KEY}
          icon="user"
          label={t("familyTv:guest.nameLabel")}
          value={name}
          placeholder={t("familyTv:guest.namePlaceholder")}
          keyboard={{ returnKeyType: "done", textContentType: "givenName", autoComplete: "off" }}
          onChangeText={(next) => onName?.(next.slice(0, FAMILY_GUEST_NAME_MAX))}
        />
      </FocusSection>
      <Caption>{t("familyTv:guest.colorLabel")}</Caption>
      <FocusSection focusKey={GUEST_COLORS_GROUP} style={styles.swatches}>
        {GUEST_COLORS.map((choice) => (
          <Swatch key={choice} tint={PROFILE_SWATCHES[choice]} focusKey={guestColorKey(choice)} selected={choice === color} label={t(`familyTv:colors.${choice}`)} onPress={onColor ? () => onColor(choice) : undefined} />
        ))}
      </FocusSection>
      <FocusSection focusKey={GUEST_ACTIONS_GROUP} style={styles.submit}>
        <PillButton label={t(creating ? "familyTv:guest.creating" : "familyTv:guest.create")} variant="brand" focusKey={GUEST_CREATE_KEY} onPress={creating ? undefined : onSubmit} />
        <PillButton label={t("common:cancel")} focusKey={GUEST_CANCEL_KEY} onPress={creating ? undefined : onCancel} />
      </FocusSection>
    </DuoStage>
  );
});

const SWATCH = 76;
const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

const Swatch = memo(function Swatch({ tint, focusKey, selected, label, onPress }: {
  tint: string;
  focusKey: string;
  selected: boolean;
  label: string;
  onPress?: () => void;
}) {
  return (
    <FocusTarget focusKey={focusKey} onPress={onPress} accessibilityLabel={label}>
      {(focused) => <SwatchBody tint={tint} selected={selected} focused={focused} />}
    </FocusTarget>
  );
});

/** Une couleur : son rond, et la coche de celle qui est retenue. Au focus, il passe au blanc comme tout bouton, sa couleur en anneau. */
function SwatchBody({ tint, selected, focused }: { tint: string; selected: boolean; focused: boolean }) {
  const p = useFocusProgress(focused);
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: 1 + LIFT * p.value }] }));
  return (
    <Animated.View style={[styles.swatch, { backgroundColor: focused ? FOCUS_WHITE : tint, borderColor: tint }, focused ? styles.ring : null, lift]}>
      {selected ? <Icon name="check" size={36} color={FOCUS_INK} /> : null}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  explain: { marginTop: 18, marginBottom: 36, maxWidth: 725 },
  swatches: { flexDirection: "row", gap: 22, marginBottom: 44, alignSelf: "stretch" },
  swatch: { width: SWATCH, height: SWATCH, borderRadius: SWATCH / 2, borderCurve: "circular", alignItems: "center", justifyContent: "center" },
  ring: { borderWidth: 8 },
  // Pleine largeur : BAS depuis la dernière couleur y mène.
  submit: { flexDirection: "row", alignItems: "center", gap: 16, alignSelf: "stretch" },
});
