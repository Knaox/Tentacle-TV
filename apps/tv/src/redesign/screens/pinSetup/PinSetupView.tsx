import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { PIN_SETUP_ACTIONS_GROUP, PIN_SETUP_CREATE_KEY, PIN_SETUP_LATER_KEY, type PinSetupReason } from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusAnchor } from "../../focus/FocusAnchor";
import { FocusGroup } from "../../focus/FocusGroup";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { DUO_WIDTH, DuoStage } from "../profiles/DuoStage";
import { PageArrival } from "../shared/PageArrival";
import { raised } from "../shared/typeset";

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
 * servira aussi à ça), puis « Créer un code PIN » et « Plus tard ». À droite,
 * son portrait, plein cadre. Retour vaut « Plus tard », décidé par l'intégration.
 *
 * Clés : `pinSetup:create`, `pinSetup:later` ; groupe `pinSetup:actions`.
 */
export const PinSetupView = memo(function PinSetupView({ model, onCreate, onLater }: {
  model: PinSetupModel;
  onCreate?: () => void;
  onLater?: () => void;
}) {
  const { t } = useTranslation("familyTv");
  const skin = useSkin();
  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      {model.kind === "offer" ? (
        <PageArrival>
          <DuoStage top={220} subject={{ id: "pin", name: model.profile.name, color: model.profile.color, uri: model.profile.avatarUri }}>
            <DisplayTitle max={116} width={DUO_WIDTH} lines={2}>{t("pinSetup.title")}</DisplayTitle>
            <Text style={[styles.body, { color: skin.ink2 }]}>{t(`pinSetup.${model.reason}`)}</Text>
            <FocusGroup focusKey={PIN_SETUP_ACTIONS_GROUP} style={styles.actions}>
              <PillButton variant="brand" label={t("pinSetup.create")} icon="lock" focusKey={PIN_SETUP_CREATE_KEY} onPress={onCreate} />
              <PillButton label={t("pinSetup.later")} focusKey={PIN_SETUP_LATER_KEY} onPress={onLater} />
            </FocusGroup>
          </DuoStage>
        </PageArrival>
      ) : <FocusAnchor />}
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  body: raised({ ...fonts.medium, fontSize: 31, lineHeight: 44, marginTop: 26, marginBottom: 44, maxWidth: 663 }),
  actions: { flexDirection: "row", gap: 16, alignItems: "center" },
});
