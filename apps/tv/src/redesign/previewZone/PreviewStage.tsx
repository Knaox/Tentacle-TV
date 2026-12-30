import { memo, useEffect, useRef, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion } from "react-native-reanimated";
import { OPEN_CARD_MOTION, PREVIEW_STAGE_RESHOW_MS, PREVIEW_ZONE_FADE, previewStageCut } from "@tentacle-tv/tv-core";
import { useStageShown, type StageRect } from "../cards/trailerPreviewPort";
import { motionTo } from "../motion/motion";
import { StageCornerContext } from "./stageCorner";

/**
 * La SCÈNE d'une page à cartes qui s'ouvrent (Apple TV, Android TV) : le
 * lecteur UNIQUE de la page, posé DERRIÈRE elle, au rectangle de la carte
 * ouverte — toujours le même : la carte focalisée se pose au bord gauche, sa
 * rangée sous l'ancrage. Pendant l'aperçu, la carte devient transparente et la
 * vidéo se voit à travers : RIEN ne dessine par-dessus une cible — tvOS ne
 * focalise jamais un élément recouvert.
 *
 * Rien d'autre ici : le titre et le haut-parleur sont à la carte (`OpenVisual`,
 * artefact « Mue TV », `.trl`). Seules les opacités s'animent, et le cadre
 * change de place sans remonter le lecteur.
 *
 * Le focus passe à un autre sujet (`subjectKey`) : la vidéo se COUPE (tv-core
 * `previewStageCut`), jamais un fondu de la vidéo de l'ancien sujet au
 * rectangle du nouveau. Le rendu qui le constate garde l'ancien rectangle et
 * éteint la scène par sa valeur animée — à la même image que la face de la
 * surface quittée revient (`useStageSurface`, même émission du magasin) ; le
 * nouveau rectangle ne vient qu'ensuite, masqué. Le fondu de sortie ne vaut
 * que sur place (fin de l'aperçu, erreur).
 */
export const PreviewStage = memo(function PreviewStage({ rect, subjectKey, video, videoShown, onLiveChange }: {
  rect: StageRect | null;
  /** La carte dont la scène tient le rectangle. */
  subjectKey: string | null;
  video: ReactNode | null;
  videoShown: boolean;
  /** Le sujet dont la vidéo se montre VRAIMENT (coupure comprise) : sa carte s'efface alors. */
  onLiveChange: (key: string | null) => void;
}) {
  const reduced = useReducedMotion();
  // L'opacité de la scène, partagée avec ses surfaces (`useStageShown`) : elles la lisent.
  const shown = useStageShown(0);
  // Le sujet dont la vidéo se montre ; un autre sujet au rectangle : coupure.
  const [liveKey, setLiveKey] = useState<string | null>(null);
  // La coupure appliquée (la scène éteinte) pour ce sujet : le nouveau rectangle peut venir.
  const [cutFor, setCutFor] = useState<string | null>(null);
  // La première vidéo : rien à couper.
  if (videoShown && liveKey === null) setLiveKey(subjectKey);
  const cut = previewStageCut(liveKey, subjectKey);
  const settled = cut && cutFor === subjectKey;
  const liveRect = useRef(rect);
  if (!cut) liveRect.current = rect;
  const cutAt = useRef(0);
  useEffect(() => {
    if (!cut) {
      shown.value = motionTo(videoShown ? 1 : 0, videoShown ? OPEN_CARD_MOTION.trailerMs : PREVIEW_ZONE_FADE.videoOutMs, reduced);
      return undefined;
    }
    if (!settled) {
      shown.value = 0;
      cutAt.current = Date.now();
      setCutFor(subjectKey);
      return undefined;
    }
    if (!videoShown) return undefined;
    // Coupée, posée au nouveau rectangle : la vidéo devient celle de ce sujet, en fondu, une fois la carte ouverte.
    const timer = setTimeout(() => setLiveKey(subjectKey), Math.max(0, cutAt.current + PREVIEW_STAGE_RESHOW_MS - Date.now()));
    return () => clearTimeout(timer);
  }, [cut, settled, subjectKey, videoShown, shown, reduced]);
  const live = !cut && videoShown ? liveKey : null;
  useEffect(() => onLiveChange(live), [live, onLiveChange]);
  const fade = useAnimatedStyle(() => ({ opacity: shown.value }));
  // Le rendu de la coupure : l'ancien rectangle, qui s'éteint ; ensuite le nouveau, masqué.
  const box = cut && !settled ? liveRect.current : rect;
  if (!box) return null;
  const frame = { left: box.x, top: box.y, width: box.width, height: box.height };
  return (
    // Au nouveau rectangle, la coupure est AUSSI un style du rendu, sur une vue à part : il n'a
    // jamais l'ancienne vidéo, quel que soit le moment où la valeur animée s'applique.
    <View pointerEvents="none" style={[styles.stage, frame, settled && styles.cut]}>
      <Animated.View style={[StyleSheet.absoluteFill, styles.clip, { borderRadius: box.radius }, fade]}>
        <StageCornerContext.Provider value={box.radius}>{video}</StageCornerContext.Provider>
      </Animated.View>
    </View>
  );
});

const styles = StyleSheet.create({
  stage: { position: "absolute" },
  clip: { overflow: "hidden", borderCurve: "circular", backgroundColor: "#0e0e10" },
  cut: { opacity: 0 },
});
