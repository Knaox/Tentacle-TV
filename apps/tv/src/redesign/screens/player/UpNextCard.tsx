import { memo } from "react";
import { Image, StyleSheet, View } from "react-native";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { CORNER_ACTIONS, CornerBox, LEAD_WIDTH } from "./Corner";
import type { PlayerLabels, UpNextModel } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * « À suivre », pendant le générique, dans le coin : l'image de l'épisode
 * suivant, son code et son titre, et deux gestes — « Lire maintenant dans
 * 8 s », « Masquer ». Lecture auto éteinte : aucun décompte, une simple
 * proposition. Clés : `upnext:play`, `upnext:dismiss` ; groupe
 * `upnext:actions` — les deux gestes, où l'intégration retient le focus.
 */

/** « À suivre · S1 · E4 ». */
export function upNextLine(upNext: string, ...parts: Array<string | undefined>): string {
  return [upNext, ...parts].filter(Boolean).join(" · ");
}

export const UpNextCard = memo(function UpNextCard({
  model,
  labels,
  onPlayNext,
  onDismiss,
}: {
  model: UpNextModel;
  labels: Pick<PlayerLabels, "upNext" | "playNow" | "dismiss">;
  onPlayNext?: () => void;
  onDismiss?: () => void;
}) {
  return (
    <CornerBox
      title={model.title}
      over={upNextLine(labels.upNext, model.code)}
      lead={(
        <View style={styles.image}>
          {model.imageUri ? <Image source={{ uri: model.imageUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : null}
        </View>
      )}
    >
      <FocusGroup focusKey="upnext:actions" style={styles.actions}>
        <PillButton variant="brand" icon="play" label={model.countdownLabel ?? labels.playNow} focusKey="upnext:play" onPress={onPlayNext} />
        <PillButton variant="glass" label={labels.dismiss} focusKey="upnext:dismiss" onPress={onDismiss} />
      </FocusGroup>
    </CornerBox>
  );
});

const styles = StyleSheet.create({
  image: { width: LEAD_WIDTH, height: 135, borderRadius: 16, overflow: "hidden", backgroundColor: PLAYER.bg3 },
  actions: CORNER_ACTIONS,
});
