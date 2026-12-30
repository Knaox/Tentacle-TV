import { memo, useEffect, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, type SharedValue } from "react-native-reanimated";
import { PREVIEW_ZONE_FADE, previewZoneWatching, previewZoneWatchingMs } from "@tentacle-tv/tv-core";
import { SoftGradient } from "../background/SoftGradient";
import { PoolLayerView, useLayerPool } from "../motion/LayerStack";
import { motionTo } from "../motion/motion";
import { RENDER } from "../render/renderProfile";
import { skinOfPalette } from "../skin/artworkSkin";
import { alpha } from "../skin/skin";
import { useSkin, useSkinColors } from "../skin/SkinProvider";
import { ZoneBackdrop } from "./ZoneBackdrop";
import { ZoneText } from "./ZoneText";
import { useZoneHint } from "./useZoneHint";
import { ZONE, type PreviewZoneModel } from "./zoneModel";

/**
 * La ZONE D'APERÇU (Apple TV, Android TV) : en haut de la page, toujours au
 * même endroit, façon Netflix au salon — le fond du titre focalisé en haut à
 * droite, TOUT ENTIER dans la zone (tv-core `PREVIEW_ZONE_MEDIA` : rien de la
 * page ne passe dessus), fondu vers la couleur de la page à gauche et en bas, sa
 * bande-annonce qui entre en fondu sur le fond à sa première image, et à
 * gauche son logo, ses métadonnées, son synopsis.
 *
 * Un CALQUE DE FOND, rien de focalisable (`pointerEvents="none"`) : la page
 * le pose en premier (`BelowZonePage`), ses rangées dessinent par-dessus, et
 * le focus n'y passe jamais — la zone suit la navigation, elle ne la retient
 * pas. Seules les opacités s'animent : changer de carte ne remet rien en page.
 *
 * `video` : le lecteur unique de la zone, fourni par l'intégration — monté
 * une fois, sa source change d'un titre à l'autre ; `videoShown` : sa première
 * image est là, au délai de l'utilisateur. `remote` : l'aperçu joue sous le
 * focus — ce que Lecture/Pause en fait, dit dans la colonne de gauche, au
 * départ puis à chaque geste (`useZoneHint`), jamais sur l'image.
 *
 * Quand la vidéo se montre (tv-core `previewZoneWatching`), le texte passe à
 * sa version allégée mais remplie, à gauche de la vidéo (`ZoneWatchText`), et
 * les voiles à gauche et en bas ne gardent que leur raccord —
 * chaque voile est en deux calques, un LÉGER toujours posé (le raccord à
 * la page, aucune arête) et le PLEIN du repos par-dessus, dont seule l'opacité
 * baisse.
 */

export interface PreviewZoneViewProps {
  model: PreviewZoneModel | null;
  /** Le héros de l'Accueil a la zone : le texte laisse la place de ses boutons. */
  heroRoom: boolean;
  video: ReactNode | null;
  videoShown: boolean;
  remote: { paused: boolean; muted: boolean } | null;
}

const { width: MEDIA_W, height: MEDIA_H } = ZONE.media;
const H_START = { x: 0, y: 0.5 };
const H_END = { x: 1, y: 0.5 };

export const PreviewZoneView = memo(function PreviewZoneView({ model, heroRoom, video, videoShown, remote }: PreviewZoneViewProps) {
  const reduced = useReducedMotion();
  const videoOpacity = useSharedValue(0);
  useEffect(() => {
    videoOpacity.value = motionTo(videoShown ? 1 : 0, videoShown ? PREVIEW_ZONE_FADE.videoInMs : PREVIEW_ZONE_FADE.videoOutMs, reduced);
  }, [videoShown, videoOpacity, reduced]);
  const videoFade = useAnimatedStyle(() => ({ opacity: videoOpacity.value }));
  // 0 au repos, 1 quand la vidéo joue : le texte se retire, les voiles s'allègent.
  const watching = previewZoneWatching({ videoShown });
  const watch = useSharedValue(0);
  useEffect(() => {
    watch.value = motionTo(watching ? 1 : 0, previewZoneWatchingMs(watching), reduced);
  }, [watching, watch, reduced]);
  const hint = useZoneHint(remote);
  // Les voiles sont de la couleur de la page, qui suit la carte focalisée (`AmbientBackdrop`) : le même
  // fondu, au même moment — son fond se prolonge dans l'image, sans arête.
  const page = useSkin().bg;
  const film = useSkinColors(skinOfPalette(model?.palette)).bg;
  const color = FOLLOWS && model?.palette ? film : page;
  const veils = useLayerPool(color, color, 3);
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      <View style={styles.media}>
        <ZoneBackdrop uri={model?.backdropUri ?? null} />
        <Animated.View style={[StyleSheet.absoluteFill, videoFade]}>{video}</Animated.View>
        {veils.map((layer) => (
          <PoolLayerView key={layer.slot} present={layer.present} motion="ambient">
            <Veils color={layer.item} watch={watch} />
          </PoolLayerView>
        ))}
      </View>
      {model ? <ZoneText model={model} heroRoom={heroRoom} watching={watching} watch={watch} hint={hint} /> : null}
    </View>
  );
});

/** Profil Lite : la page garde la couleur du thème, la zone aussi. */
const FOLLOWS = RENDER.ambientFollow === "focus";

/** Les voiles de l'image, d'une couleur : ceux qui restent (le raccord à la page), et ceux du repos. */
const Veils = memo(function Veils({ color, watch }: { color: string; watch: SharedValue<number> }) {
  const rest = useAnimatedStyle(() => ({ opacity: 1 - watch.value }));
  const veil = (a: number) => alpha(color, a);
  return (
    <>
      {/* Le haut fondu : la bande noire d'une bande-annonce LETTERBOXÉE (incrustée dans le fichier,
          « cover » n'en rogne pas toujours tout) s'y perd. */}
      <SoftGradient width={MEDIA_W} height={MEDIA_H} colors={[veil(1), veil(0)]} locations={[0, 0.14]} />
      {/* Les raccords, toujours là : le bord gauche (là où le texte se pose) et le bas, fini AU bord
          de la zone — la page commence sur la couleur du voile. */}
      <SoftGradient width={MEDIA_W} height={MEDIA_H} colors={[veil(1), veil(0.4), veil(0)]} locations={[0, 0.1, 0.3]} start={H_START} end={H_END} />
      <SoftGradient width={MEDIA_W} height={MEDIA_H} colors={[veil(0), veil(0.55), veil(1)]} locations={[0.6, 0.86, 1]} />
      {/* Les voiles pleins du repos, par-dessus — à gauche (le texte s'y lit), puis en bas : ils
          s'effacent pendant que la vidéo se montre. */}
      <Animated.View style={[StyleSheet.absoluteFill, rest]}>
        <SoftGradient width={MEDIA_W} height={MEDIA_H} colors={[veil(1), veil(0.72), veil(0)]} locations={[0, 0.24, 0.62]} start={H_START} end={H_END} />
        <SoftGradient width={MEDIA_W} height={MEDIA_H} colors={[veil(0), veil(0.6), veil(1)]} locations={[0.36, 0.72, 1]} />
      </Animated.View>
    </>
  );
});

const styles = StyleSheet.create({
  media: { position: "absolute", top: 0, right: 0, width: MEDIA_W, height: MEDIA_H, overflow: "hidden" },
});
