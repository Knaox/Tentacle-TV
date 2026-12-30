import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { BACK_BUTTON_SIZE, BACK_TOP, BackButton } from "../../controls/BackButton";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { Presented } from "../../motion/Presented";
import { colors } from "../../theme/tokens";
import { CornerBox } from "./Corner";
import type { PlaybackTroubleModel, TroubleActionKey, TroublePanelModel, TroublePillKey } from "./playbackTroubleTypes";
import { PLAYER_EDGE } from "./playerLayout";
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
 *   (l'intégration). Activé, l'habillage recule et la croix Retour paraît en
 *   haut à gauche, comme partout : elle referme le lecteur. Clés :
 *   `trouble:retry`, `trouble:quality`, `trouble:back` (la croix) ; groupes
 *   `trouble:actions`, `trouble:bridge` (le pont entre la croix et le panneau)
 *   et `trouble:screen` — l'écran entier, croix comprise, où l'intégration
 *   retient le focus.
 *
 * Aucun des deux ne coupe la lecture ; tous deux se retirent seuls quand elle
 * reprend.
 */

const FOCUS_KEYS: Record<TroublePillKey, string> = {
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
      <CornerBox title={model.title} body={model.detail} status={model.status} lift={lift}>
        <FocusGroup focusKey="trouble:actions" style={styles.actions}>
          {model.actions.map((action) => (
            <PillButton
              key={action.key}
              icon={action.icon}
              label={action.label}
              focusKey={FOCUS_KEYS[action.key]}
              onPress={() => onAction?.(action.key)}
            />
          ))}
        </FocusGroup>
      </CornerBox>
      {/* À la place de celle de l'habillage, qui vient de reculer ; le pont la
          relie au panneau, rien n'étant aligné entre eux. */}
      {model.active ? (
        <>
          <View style={styles.back}>
            <BackButton focusKey="trouble:back" onPress={() => onAction?.("back")} />
          </View>
          <FocusGroup focusKey="trouble:bridge" style={styles.bridge} />
        </>
      ) : null}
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
  back: { position: "absolute", top: BACK_TOP, left: PLAYER_EDGE },
  // Toute la largeur, sous la croix et au-dessus du panneau.
  bridge: { position: "absolute", left: 0, right: 0, top: BACK_TOP + BACK_BUTTON_SIZE + 24, height: 130 },
  actions: { flexDirection: "row", gap: 16 },
});
