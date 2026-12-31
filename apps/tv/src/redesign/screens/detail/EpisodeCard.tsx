import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { CardFrame } from "../../cards/CardFrame";
import { CardPicture } from "../../cards/CardPicture";
import { useCardFrame } from "../../cards/cardSizeMode";
import { CardShell } from "../../cards/CardShell";
import { useCardFocused } from "../../cards/useCardFocused";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { usePageFocus } from "./DetailStage";
import type { EpisodeModel } from "./detailTypes";
import { StillCaption } from "./StillCaption";
import { StillMarks } from "./StillMarks";

/**
 * La grande vignette d'un épisode (528 × 297, artefact « Mue TV », `.epc`) :
 * son image, la coche « vu » ou ce qui en est lu ; dessous « 3. Llamigos »,
 * « Encore 1 min · 2:30 » et son résumé. OK le lit, l'appui maintenu ouvre ses
 * options. La taille des cartes réglée la change aussi. L'image suit le pouce, la légende reste droite (`CardShell`).
 */
export const EPISODE_CARD = { width: 528, height: 297, radius: 16 } as const;

/** Sans image : le numéro de l'épisode, en grand, sur la couleur de la page. */
function MissingStill({ number }: { number?: number }) {
  const { bg2, fill2 } = useSkin();
  return (
    <View style={[styles.missing, { backgroundColor: bg2 }]}>
      <Text style={[styles.missingNumber, { color: fill2 }]}>{number ?? ""}</Text>
    </View>
  );
}

export const EpisodeCard = memo(function EpisodeCard({ episode, focusKey, onPress, onLongPress }: {
  episode: EpisodeModel;
  focusKey: string;
  onPress?: () => void;
  onLongPress?: () => void;
}) {
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, usePageFocus());
  const { width, height, radius } = useCardFrame(EPISODE_CARD);
  return (
    <CardShell
      focusKey={focusKey}
      width={width}
      frameHeight={height}
      onPress={onPress}
      onLongPress={onLongPress}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={[episode.title, episode.meta].filter(Boolean).join(", ")}
      frame={
        <CardFrame width={width} height={height} radius={radius} focused={focused} clip={false}>
          {episode.imageUri ? (
            <CardPicture uri={episode.imageUri} radius={radius} />
          ) : (
            <MissingStill number={episode.number} />
          )}
          <StillMarks watched={episode.watched} progress={episode.progress} />
        </CardFrame>
      }
    >
      <StillCaption title={episode.number !== undefined ? `${episode.number}. ${episode.title}` : episode.title} detail={episode.meta} overview={episode.overview} />
    </CardShell>
  );
});

const styles = StyleSheet.create({
  missing: { flex: 1, borderRadius: EPISODE_CARD.radius, borderCurve: "circular", justifyContent: "flex-end", paddingHorizontal: 26, paddingBottom: 6 },
  missingNumber: { ...fonts.display, fontSize: 180, lineHeight: 190 },
});
