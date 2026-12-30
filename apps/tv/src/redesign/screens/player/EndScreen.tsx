import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated from "react-native-reanimated";
import { BACK_TOP, BackButton } from "../../controls/BackButton";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { useOverlayArrival } from "../../motion/useOverlayArrival";
import { SceneArt } from "../../scene/SceneArt";
import { skinOfPalette } from "../../skin/artworkSkin";
import { SkinProvider, useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { PLAYER_EDGE } from "./playerLayout";
import type { EndScreenModel, PlayerLabels } from "./playerTypes";
import { upNextLine } from "./UpNextCard";

/**
 * La VRAIE fin d'un épisode, plein écran : ce n'est plus le lecteur, c'est
 * déjà la suite. L'image de l'épisode suivant aux couleurs de sa série, son
 * titre en très grand, le début de son résumé, et « Lire maintenant dans
 * 8 s ». La refuser sort du lecteur : la croix Retour, en haut à gauche comme
 * partout. Clés : `end:play`, `end:leave` (la croix) ; groupes `end:actions`
 * et `end:screen` — l'écran entier, croix comprise, où l'intégration retient
 * le focus.
 */

const TEXT_WIDTH = 1100;

export const EndScreen = memo(function EndScreen(props: {
  model: EndScreenModel;
  labels: Pick<PlayerLabels, "upNext" | "playNow">;
  onPlayNext?: () => void;
  onLeave?: () => void;
}) {
  const skin = skinOfPalette(props.model.palette);
  return (
    <SkinProvider skin={skin}>
      <Scene {...props} />
    </SkinProvider>
  );
});

function Scene({ model, labels, onPlayNext, onLeave }: Parameters<typeof EndScreen>[0]) {
  const skin = useSkin();
  // Elle arrive comme une page : en fondu, son texte montant de quelques points (Apple TV).
  const { body } = useOverlayArrival("y", 16, "page");
  return (
    <Animated.View style={[StyleSheet.absoluteFill, { backgroundColor: skin.bg }, body]}>
      <FocusGroup focusKey="end:screen" style={StyleSheet.absoluteFill}>
        <SceneArt uri={model.imageUri ?? model.backdropUri} skin={skinOfPalette(model.palette)} />
        <View style={styles.column}>
          <Text style={[styles.over, { color: skin.key }]} numberOfLines={1}>{upNextLine(labels.upNext, model.seriesTitle, model.code)}</Text>
          <DisplayTitle width={TEXT_WIDTH}>{model.title}</DisplayTitle>
          {model.overview ? <Text style={[styles.overview, { color: skin.ink2 }]} numberOfLines={3}>{model.overview}</Text> : null}
          <FocusGroup focusKey="end:actions" style={styles.actions}>
            <PillButton variant="brand" icon="play" label={model.countdownLabel ?? labels.playNow} focusKey="end:play" onPress={onPlayNext} />
          </FocusGroup>
        </View>
        <View style={styles.back}>
          <BackButton focusKey="end:leave" onPress={onLeave} />
        </View>
      </FocusGroup>
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  column: { position: "absolute", left: PLAYER_EDGE, bottom: 84, width: TEXT_WIDTH },
  over: { ...fonts.text[650], fontSize: 30, lineHeight: 42, marginBottom: 14 },
  overview: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginTop: 26, maxWidth: 952 },
  actions: { flexDirection: "row", gap: 16, marginTop: 36 },
  // Au-dessus de la colonne : HAUT depuis « Lire maintenant » y monte (alignés).
  back: { position: "absolute", top: BACK_TOP, left: PLAYER_EDGE },
});
