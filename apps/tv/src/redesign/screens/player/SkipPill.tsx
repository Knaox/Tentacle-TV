import { memo } from "react";
import { StyleSheet } from "react-native";
import { FocusGroup } from "../../focus/FocusGroup";
import type { IconName } from "../../icons/Icon";
import { Corner } from "./Corner";
import { PlayerButton } from "./PlayerButton";
import { ACTIONS_GAP, CORNER_RAISE } from "./playerLayout";
import type { SkipPillModel } from "./playerTypes";

/**
 * Le bouton de saut, dans le coin : un passage à sauter (intro, résumé,
 * aperçu, générique, post-générique), la fin d'un film, ou « Aller à
 * l'épisode suivant ». Manuel, il se contente de se proposer ; quand il part
 * tout seul, la ligne de son bas se remplit et « Masquer » l'accompagne
 * (c'est lui que l'intégration focalise). Mis en sourdine, il ne reparaît
 * qu'avec l'habillage, sans « Masquer ».
 *
 * Habillage visible : il MONTE au-dessus de l'heure de fin. Clés :
 * `player:skip`, `player:skip-dismiss` ; groupe `player:skip-island` — les
 * deux boutons, que l'intégration peut tenir ensemble pendant un décompte et
 * d'où elle ressort vers les commandes.
 */

const ICON: Record<SkipPillModel["kind"], IconName> = {
  segment: "skipNext",
  end: "logout",
  next: "skipNext",
};

export const SkipPill = memo(function SkipPill({
  model,
  raised,
  dismissLabel,
  onSkip,
  onDismiss,
}: {
  model: SkipPillModel;
  raised: boolean;
  dismissLabel: string;
  onSkip?: () => void;
  onDismiss?: () => void;
}) {
  return (
    <Corner lift={raised ? CORNER_RAISE : 0}>
      <FocusGroup focusKey="player:skip-island" style={styles.island} pointerEvents="box-none">
        <PlayerButton
          floating
          icon={ICON[model.kind]}
          label={model.label}
          text={model.label}
          countdown={model.countdown}
          focusKey="player:skip"
          onPress={onSkip}
        />
        {model.refusable ? (
          <PlayerButton floating label={dismissLabel} text={dismissLabel} focusKey="player:skip-dismiss" onPress={onDismiss} />
        ) : null}
      </FocusGroup>
    </Corner>
  );
});

const styles = StyleSheet.create({
  island: { flexDirection: "row", alignItems: "center", gap: ACTIONS_GAP },
});
