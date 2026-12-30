import { memo, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import {
  RAIL_SETUP_APPLY_ACTIONS_GROUP,
  RAIL_SETUP_APPLY_CONFIRM_KEY,
  RAIL_SETUP_APPLY_DECLINE_KEY,
  RAIL_SETUP_APPLY_TILES_GROUP,
  railSetupApplyEnabled,
  railSetupApplyTileKey,
} from "@tentacle-tv/tv-core";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusSection } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { DuoStage } from "../profiles/DuoStage";
import { ProfileAvatar } from "../profiles/ProfileAvatar";
import type { RailSetupModel, RailSetupViewProps } from "./railSetupTypes";

type ApplyModel = Extract<RailSetupModel, { kind: "apply" }>;

/**
 * « Appliquer aussi à d'autres profils ? » — l'étape du PROPRIÉTAIRE, après
 * « Continuer » (ou depuis Réglages › Navigation) : les autres profils de
 * cette TV, une ligne chacun, à cocher, et le portrait de celui qu'on vise ;
 * dessous, « Appliquer à 2 profils » et « Non merci » (« Annuler »
 * depuis les réglages). « Appliquer » reste estompé et hors d'atteinte tant
 * qu'aucun profil n'est coché (tv-core `railSetupApplyEnabled`). Un profil déjà
 * configuré le dit, et reste cochable : appliquer remplace sa barre.
 */
export const RailSetupApply = memo(function RailSetupApply({ model, onToggleTarget, onApply, onDecline }: {
  model: ApplyModel;
} & Pick<RailSetupViewProps, "onToggleTarget" | "onApply" | "onDecline">) {
  const { t } = useTranslation("nav");
  const skin = useSkin();
  const [aimed, setAimed] = useState<string | null>(null);
  const face = model.targets.find((target) => target.userId === aimed) ?? model.targets[0];
  const selected = model.targets.filter((target) => target.selected).map((target) => target.userId);
  const enabled = railSetupApplyEnabled(selected) && !model.busy;
  const confirm = selected.length > 0 ? t("railSetup.applyConfirmCount", { count: selected.length }) : t("railSetup.applyConfirm");

  return (
    <DuoStage subject={face ? { id: face.userId, name: face.name, color: face.color, uri: face.avatarUri } : null} width={WIDTH} style={styles.column}>
      <DisplayTitle width={WIDTH} max={116}>{t("railSetup.applyTitle")}</DisplayTitle>
      <Text style={[styles.subtitle, { color: skin.ink2 }]}>{t("railSetup.applySubtitle")}</Text>
      <FocusSection focusKey={RAIL_SETUP_APPLY_TILES_GROUP}>
        {model.targets.map((target, index) => (
          <ListRow
            key={target.userId}
            focusKey={railSetupApplyTileKey(index)}
            title={target.name}
            note={target.setupDone ? t("railSetup.alreadySet") : undefined}
            leading={<ProfileAvatar name={target.name} color={target.color} uri={target.avatarUri} size={64} />}
            checked={target.selected}
            disabled={model.busy}
            accessibilityLabel={[target.name, t(target.selected ? "railSetup.selected" : "railSetup.notSelected"), target.setupDone ? t("railSetup.alreadySet") : null].filter(Boolean).join(", ")}
            onPress={onToggleTarget ? () => onToggleTarget(target.userId) : undefined}
            onFocusChange={(focused) => {
              if (focused) setAimed(target.userId);
            }}
          />
        ))}
      </FocusSection>
      <FocusGroup focusKey={RAIL_SETUP_APPLY_ACTIONS_GROUP} style={styles.actions}>
        <View needsOffscreenAlphaCompositing={false} style={enabled ? null : styles.dimmed}>
          <PillButton variant="brand" label={confirm} focusKey={RAIL_SETUP_APPLY_CONFIRM_KEY} disabled={!enabled} onPress={onApply} />
        </View>
        <PillButton
          label={t(model.origin === "settings" ? "railSetup.applyCancel" : "railSetup.applyDecline")}
          focusKey={RAIL_SETUP_APPLY_DECLINE_KEY}
          disabled={model.busy}
          onPress={onDecline}
        />
      </FocusGroup>
    </DuoStage>
  );
});

/** La colonne de l'artefact : 840 points, à 150 du haut. */
const WIDTH = 840;

const styles = StyleSheet.create({
  column: { paddingTop: 150 },
  subtitle: { ...fonts.medium, fontSize: 28, lineHeight: 39, marginTop: 20.4, marginBottom: 34.4 },
  // Pleine largeur : BAS depuis n'importe quelle ligne y trouve une cible.
  actions: { flexDirection: "row", gap: 16, alignItems: "center", alignSelf: "stretch", marginTop: 34 },
  dimmed: { opacity: 0.4 },
});
