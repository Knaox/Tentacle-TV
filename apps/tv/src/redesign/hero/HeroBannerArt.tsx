import { memo, useMemo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { PREVIEW_ZONE_FADE } from "@tentacle-tv/tv-core";
import { KeyHint } from "../controls/KeyHint";
import { Reveal } from "../motion/Reveal";
import { useSwap } from "../motion/useSwap";
import { ZoneSynopsis } from "../previewZone/ZoneSynopsis";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { HeroStrip } from "./HeroStrip";
import type { HeroModel } from "./heroTypes";
import { hintParts } from "./hintParts";
import { MetaLine } from "./MetaLine";
import { SCENE } from "./sceneLayout";
import { SCENE_TEXT_RISE } from "./sceneMotion";
import { TitleArt } from "./TitleArt";

/**
 * Ce que la SCÈNE écrit (artefact « Mue TV », `told`) : la raison dans la
 * couleur vive, le titre géant ou son logo, la ligne d'infos, le résumé en
 * phrases entières, ce que font OK et OK maintenu ; puis la bande des titres.
 * Le texte change d'un bloc quand la bannière tourne (`useSwap`), pendant que
 * l'image et la couleur de la page fondent ; sur Apple TV, il monte un peu.
 */
const LOGO = { width: 760, height: 230 } as const;

export const HeroBannerArt = memo(function HeroBannerArt({ hero, focused, okHint, holdHint }: {
  hero: HeroModel;
  focused: boolean;
  okHint: string;
  holdHint: string;
}) {
  const skin = useSkin();
  const { shown, progress } = useSwap(hero.id, hero, PREVIEW_ZONE_FADE.textMs, PREVIEW_ZONE_FADE.backdropMs);
  const rise = useAnimatedStyle(() =>
    SCENE_TEXT_RISE === 0 ? { opacity: progress.value } : { opacity: progress.value, transform: [{ translateY: SCENE_TEXT_RISE * (1 - progress.value) }] },
  );
  const hints = useMemo(() => [hintParts(okHint), hintParts(holdHint)], [okHint, holdHint]);
  // Une reprise se dit par la bande et par ce qu'il en reste : l'accroche n'est que pour une suggestion.
  const lead = shown.reason ?? (shown.primary.progress === undefined ? shown.kicker : undefined);
  const strip = hero.strip && hero.strip.length > 1 ? hero.strip : null;
  return (
    <View style={[styles.stack, strip ? null : styles.alone]}>
      <Animated.View style={[styles.text, rise]}>
        {lead ? <Text style={[styles.lead, { color: skin.key }]} numberOfLines={1}>{lead}</Text> : null}
        <TitleArt title={shown.title} logoUri={shown.logoUri} maxWidth={shown.logoUri ? LOGO.width : SCENE.textWidth} maxHeight={LOGO.height} fontSize={200} />
        {shown.meta.length > 0 ? <View style={styles.meta}><MetaLine items={shown.meta} singleLine /></View> : null}
        {shown.synopsis ? <ZoneSynopsis synopsis={shown.synopsis} lines={2} width={SCENE.synopsisWidth} textStyle={[styles.synopsis, { color: skin.ink2 }]} /> : null}
      </Animated.View>
      {/* Sa place reste prise sans le focus : le texte ne bouge pas. */}
      <View style={styles.hint}>
        <Reveal shown={focused}><KeyHint hints={hints} /></Reveal>
      </View>
      {strip ? <View style={styles.strip}><HeroStrip items={strip} current={hero.page?.index ?? 0} focused={focused} /></View> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  stack: { ...StyleSheet.absoluteFillObject, justifyContent: "flex-end" },
  alone: { paddingBottom: SCENE.bottomGap },
  text: { width: SCENE.textWidth, alignItems: "flex-start" },
  lead: { ...fonts.semibold, fontSize: 30, lineHeight: 42, marginBottom: 14 },
  meta: { marginTop: 26, marginBottom: 12, alignSelf: "stretch" },
  synopsis: { ...fonts.medium, fontSize: 28, lineHeight: 40 },
  hint: { marginTop: 22, height: 44, justifyContent: "center" },
  strip: { marginTop: SCENE.stripGap },
});
