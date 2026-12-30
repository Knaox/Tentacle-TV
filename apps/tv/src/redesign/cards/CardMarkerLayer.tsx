import { memo } from "react";
import { StyleSheet, View } from "react-native";
import type { CardMarkers } from "@tentacle-tv/shared";
import { ProgressBar } from "../controls/ProgressBar";
import { Icon } from "../icons/Icon";
import { FOCUS_WHITE } from "../skin/skin";
import { MARK_BG, MARKER_INSET, PROGRESS_BAR, SEEN_MARK } from "./cardMarkerGeometry";

/**
 * Les marques AU REPOS d'une carte, dans son image : la coche « vu » en haut à
 * droite, et ce qui est lu, au dégradé, au pied. Rien d'autre — une page porte
 * des dizaines de cartes, et leur affiche doit rester une affiche. La note,
 * Ma liste, le favori et la qualité paraissent au focus : dans la carte
 * ouverte (`openRow/OpenFlap`), ou dans l'image d'une carte qui ne s'ouvre pas
 * (`CardFocusMarks`).
 */
export const CardMarkerLayer = memo(function CardMarkerLayer({ markers, progress, compact = false }: {
  markers: CardMarkers;
  /** 0 à 1. */
  progress?: number;
  /** Une petite image (une affiche de grille, une ligne d'épisode) : des marques plus petites. */
  compact?: boolean;
}) {
  const seen = markers.statuses.includes("watched");
  const read = progress !== undefined && progress > 0.01;
  if (!seen && !read) return null;
  const size = compact ? SEEN_MARK.sizeCompact : SEEN_MARK.size;
  const inset = compact ? PROGRESS_BAR.insetCompact : PROGRESS_BAR.inset;
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      {seen ? (
        <View style={[styles.seen, { width: size, height: size, borderRadius: size / 2 }]}>
          <Icon name="check" size={compact ? SEEN_MARK.glyphCompact : SEEN_MARK.glyph} color={FOCUS_WHITE} strokeWidth={3} />
        </View>
      ) : null}
      {read ? (
        <View style={[styles.bar, { left: inset, right: inset, bottom: inset }]}>
          <ProgressBar value={Math.min(1, progress)} />
        </View>
      ) : null}
    </View>
  );
});

const styles = StyleSheet.create({
  seen: { position: "absolute", top: MARKER_INSET, right: MARKER_INSET, alignItems: "center", justifyContent: "center", backgroundColor: MARK_BG },
  bar: { position: "absolute" },
});
