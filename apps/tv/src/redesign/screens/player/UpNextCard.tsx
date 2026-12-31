import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { CORNER_ACTIONS, CORNER_BOX_INNER, CornerBox } from "./Corner";
import type { PlayerLabels, UpNextModel } from "./playerTypes";
import { PLAYER } from "./surfaces";
import { READABLE } from "../../text/readable";

/**
 * « À suivre », pendant le générique, dans le coin : l'image de l'épisode
 * suivant, son code et son titre, et deux gestes — « Lire maintenant dans
 * 8 s », « Masquer ». Lecture auto éteinte : aucun décompte, une simple
 * proposition. Clés : `upnext:play`, `upnext:dismiss` ; groupe
 * `upnext:actions` — les deux gestes, où l'intégration retient le focus.
 */

const IMAGE = { width: 240, height: 135 };
const GAP = 24;

export const UpNextCard = memo(function UpNextCard({ model, labels, onPlayNext, onDismiss }: {
  model: UpNextModel;
  labels: Pick<PlayerLabels, "playNow" | "dismiss">;
  onPlayNext?: () => void;
  onDismiss?: () => void;
}) {
  return (
    <CornerBox>
      <View style={styles.head}>
        <View style={styles.image}>
          {model.imageUri ? <Image source={{ uri: model.imageUri }} style={styles.picture} resizeMode="cover" fadeDuration={0} /> : null}
        </View>
        <View {...READABLE} accessibilityLiveRegion="polite" style={styles.words}>
          <Text style={styles.kicker} numberOfLines={1}>{model.kicker}</Text>
          <DisplayTitle max={62} lines={2} width={CORNER_BOX_INNER - IMAGE.width - GAP}>{model.title}</DisplayTitle>
        </View>
      </View>
      <FocusGroup focusKey="upnext:actions" style={CORNER_ACTIONS}>
        <PillButton variant="brand" icon="play" label={model.countdownLabel ?? labels.playNow} focusKey="upnext:play" onPress={onPlayNext} />
        <PillButton variant="glass" label={labels.dismiss} focusKey="upnext:dismiss" onPress={onDismiss} />
      </FocusGroup>
    </CornerBox>
  );
});

const styles = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: GAP, marginBottom: 26 },
  image: { ...IMAGE, borderRadius: 16, borderCurve: "circular", backgroundColor: PLAYER.bg3 },
  picture: { ...IMAGE, borderRadius: 16, borderCurve: "circular" },
  // Centré contre l'image, le texte tombait un point trop bas.
  words: { paddingBottom: 2 },
  kicker: { ...fonts.text[500], fontSize: 28, lineHeight: 40, color: PLAYER.ink3 },
});
