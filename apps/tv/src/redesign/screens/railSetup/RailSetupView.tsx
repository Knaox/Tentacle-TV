import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn } from "react-native-reanimated";
import { FocusAnchor } from "../../focus/FocusAnchor";
import { MOTION_ENABLED } from "../../motion/motion";
import { useSkin } from "../../skin/SkinProvider";
import { RailSetupApply } from "./RailSetupApply";
import { RailSetupLibraries } from "./RailSetupLibraries";
import type { RailSetupViewProps } from "./railSetupTypes";

export type { RailSetupLibrary, RailSetupModel, RailSetupTarget, RailSetupViewProps } from "./railSetupTypes";

/**
 * La PRÉCONFIGURATION de la barre (`RailSetup`, Apple TV et Android TV) —
 * une fois par profil et par appareil, avant l'accueil : « Quelles
 * bibliothèques dans votre barre ? ». Aux couleurs du thème.
 *
 * Trois visages, que l'intégration choisit (`model`) :
 * - `waiting` : le socle ne sait pas encore — le fond seul, rien à lire, et
 *   l'ancre qui tient le focus (un serveur lent la fait durer cinq secondes) ;
 * - `libraries` : la liste, la barre, « Continuer » et « Passer » ;
 * - `apply` : l'étape du propriétaire, « Appliquer aussi à d'autres profils ? ».
 *
 * Aucune croix : Retour vaut « Passer » (ou « Non merci »), décidé par
 * l'intégration (tv-core `railSetupBackAction`).
 *
 * Clés : `railSetup:row:<i>`, `railSetup:continue`, `railSetup:skip` ; `railSetup:applyTile:<i>`, `railSetup:applyConfirm`,
 * `railSetup:applyDecline` ; groupes `railSetup:list`, `railSetup:actions`,
 * `railSetup:applyTiles`, `railSetup:applyActions`.
 */
export const RailSetupView = memo(function RailSetupView(props: RailSetupViewProps) {
  const { model } = props;
  const skin = useSkin();
  return (
    <View style={[styles.root, { backgroundColor: skin.bg }]}>
      {model.kind === "waiting" ? <FocusAnchor /> : (
        <Animated.View key={model.kind} entering={MOTION_ENABLED ? FadeIn.duration(260) : undefined} style={styles.fill}>
          {model.kind === "libraries" ? (
            <RailSetupLibraries
              model={model}
              onTogglePin={props.onTogglePin}
              onContinue={props.onContinue}
              onSkip={props.onSkip}
            />
          ) : (
            <RailSetupApply model={model} onToggleTarget={props.onToggleTarget} onApply={props.onApply} onDecline={props.onDecline} />
          )}
        </Animated.View>
      )}
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  fill: { flex: 1 },
});
