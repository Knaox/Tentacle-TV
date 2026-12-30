import { memo } from "react";
import { StyleSheet } from "react-native";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { Presented } from "../../motion/Presented";
import { colors } from "../../theme/tokens";
import { CORNER_ACTIONS, CornerBox, CornerWords } from "./Corner";
import type { PlaybackTroubleModel, TroubleActionKey, TroublePanelModel } from "./playbackTroubleTypes";
import { PlayerNotice } from "./PlayerNotice";

/**
 * Le message-outil du lecteur, quand un serveur ne répond plus — un OUTIL plus
 * qu'un avertissement : il dit ce qui se passe, ce qui marche encore, ce qui
 * va se passer, et offre les gestes utiles.
 *
 * - L'AVIS (`notice`), en haut à droite, jamais focalisable : la lecture
 *   continue sur ce qui est chargé, ou elle vient de reprendre. Il ne demande
 *   rien.
 * - Le PANNEAU (`panel`), dans le coin : la lecture est arrêtée. Il paraît sans
 *   prendre le focus ; c'est le premier geste de l'utilisateur qui l'active
 *   (l'intégration), et l'habillage recule alors. Retour quitte la lecture.
 *   Clés : `trouble:retry`, `trouble:quality` ; groupes `trouble:actions` et
 *   `trouble:screen` — l'écran entier, où l'intégration retient le focus.
 *
 * Aucun des deux ne coupe la lecture ; tous deux se retirent seuls quand elle
 * reprend.
 */

const FOCUS_KEYS: Record<TroubleActionKey, string> = {
  retry: "trouble:retry",
  quality: "trouble:quality",
};

const Panel = memo(function Panel({ model, lift, onAction }: {
  model: TroublePanelModel;
  lift: number;
  onAction?: (key: TroubleActionKey) => void;
}) {
  return (
    <FocusGroup focusKey="trouble:screen" style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <CornerBox lift={lift}>
        <CornerWords title={model.title} body={model.detail} status={model.status} />
        <FocusGroup focusKey="trouble:actions" style={styles.actions}>
          {/* Un signe pour le geste principal seulement : les deux tiennent sur la ligne. */}
          {model.actions.map((action, index) => (
            <PillButton
              key={action.key}
              icon={index === 0 ? action.icon : undefined}
              label={action.label}
              focusKey={FOCUS_KEYS[action.key]}
              onPress={() => onAction?.(action.key)}
            />
          ))}
        </FocusGroup>
      </CornerBox>
    </FocusGroup>
  );
});

export const PlaybackTrouble = memo(function PlaybackTrouble({ model, lift = 0, onAction }: {
  model: PlaybackTroubleModel | null;
  /** Ce que le panneau monte : l'habillage, ou une autre proposition, tient le coin. */
  lift?: number;
  onAction?: (key: TroubleActionKey) => void;
}) {
  return (
    <>
      <Presented value={model?.mode === "notice" ? model : null} motion="reveal">
        {(notice, appear) => (
          <PlayerNotice
            icon={notice.icon}
            tint={notice.tone === "success" ? colors.successFg : colors.warningFg}
            title={notice.title}
            detail={notice.detail}
            countdown={notice.countdown}
            appear={appear}
          />
        )}
      </Presented>
      {/* Sans sortie jouée : un focalisable gardé vivant le temps d'une sortie
          retient le focus (ses guides), et la lecture reprend dessous. */}
      {model?.mode === "panel" ? <Panel model={model} lift={lift} onAction={onAction} /> : null}
    </>
  );
});

const styles = StyleSheet.create({
  actions: { ...CORNER_ACTIONS, marginTop: 28 },
});
