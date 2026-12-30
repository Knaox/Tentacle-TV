import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { PIN_SETUP_ACTIONS_GROUP, PIN_SETUP_CREATE_KEY, PIN_SETUP_LATER_KEY, type PinSetupReason } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { MOTION_ENABLED } from "../../motion/motion";
import { DisplayTitle } from "../../text/DisplayTitle";
import { colors, fonts, text } from "../../theme/tokens";
import { DUO_WIDTH, DuoStage } from "../profiles/DuoStage";

export interface PinSetupProfile {
  name: string;
  color: FamilyProfileColor;
  /** Le portrait Jellyfin ; absent → l'initiale. */
  avatarUri?: string;
}

export type PinSetupModel =
  /** On ne sait pas encore (ou l'étape cède la place) : le fond seul, rien à lire. */
  | { kind: "waiting" }
  | { kind: "offer"; profile: PinSetupProfile; reason: PinSetupReason };

/**
 * Le CODE PIN CONSEILLÉ (`PinSetup`, Apple TV et Android TV) — la première
 * fenêtre du premier passage dans un profil, avant la barre. À gauche, pourquoi
 * c'est conseillé (et, pour qui gérerait la famille avec un code, qu'il lui
 * servira aussi à ça), puis « Créer un code PIN » et « Plus tard » ; dessous, où
 * le retrouver : Réglages › Compte. À droite, son portrait, plein cadre. Aucune
 * croix — Retour vaut « Plus tard », décidé par l'intégration.
 *
 * Clés : `pinSetup:create`, `pinSetup:later` ; groupe `pinSetup:actions`.
 */
export const PinSetupView = memo(function PinSetupView({ model, onCreate, onLater }: {
  model: PinSetupModel;
  onCreate?: () => void;
  onLater?: () => void;
}) {
  const { t } = useTranslation("familyTv");
  return (
    <View style={styles.root}>
      {model.kind === "offer" ? (
        <Animated.View entering={MOTION_ENABLED ? FadeIn.duration(260) : undefined} style={styles.fill}>
          <DuoStage centered subject={{ id: "pin", name: model.profile.name, color: model.profile.color, uri: model.profile.avatarUri }}>
            <Text style={styles.kicker} numberOfLines={1}>{t("pinSetup.kicker", { name: model.profile.name })}</Text>
            <DisplayTitle max={116} width={DUO_WIDTH} lines={3}>{t("pinSetup.title")}</DisplayTitle>
            <Text style={styles.body}>{`${t(`pinSetup.${model.reason}`)} ${t("pinSetup.sameCode")}`}</Text>
            <FocusGroup focusKey={PIN_SETUP_ACTIONS_GROUP} style={styles.actions}>
              <PillButton variant="brand" label={t("pinSetup.create")} icon="lock" focusKey={PIN_SETUP_CREATE_KEY} onPress={onCreate} />
              <PillButton label={t("pinSetup.later")} focusKey={PIN_SETUP_LATER_KEY} onPress={onLater} />
            </FocusGroup>
            <Text style={styles.hint}>{t("pinSetup.settingsHint")}</Text>
          </DuoStage>
        </Animated.View>
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1, backgroundColor: colors.bgTop },
  fill: { flex: 1 },
  kicker: { ...fonts.bold, fontSize: 30, lineHeight: 40, color: colors.accent, marginBottom: 18 },
  body: { ...fonts.medium, fontSize: 31, lineHeight: 44, color: colors.textSecondary, marginTop: 28, maxWidth: 760 },
  // Une marge où le bouton focalisé grandit sans être coupé.
  actions: { flexDirection: "row", gap: 22, alignItems: "center", marginTop: 44 },
  hint: { ...text.small, marginTop: 34 },
});
