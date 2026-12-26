import { memo, useCallback, useRef, useState } from "react";
import { StyleSheet, View, useWindowDimensions, type GestureResponderEvent, type LayoutChangeEvent } from "react-native";
import Animated, { measure, runOnJS, useAnimatedReaction, useAnimatedRef } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { Bone, ColorRibbon, Lines, Press, Row, Section, TextLink, useKitSize, useSkin } from "@/kit";
import { useOwnPage } from "@/kit/shell/pageUnder";
import { openPlayer } from "@/player/openPlayer";
import { useReel } from "./useReel";

/** À cette distance sous l'écran, la rangée se prépare : elle est là quand le doigt y arrive. */
const AHEAD = 420;
/** Au-delà, les chapitres se déplient. */
const FEW = 5;

/**
 * LE FILM EN COULEURS : une couleur par instant, du premier plan au générique. Toucher mène à cet instant ; les chapitres
 * dessous, s'il en a. Sans ruban (données mobiles, pas de vignettes), les chapitres seuls ; sans eux non plus, rien.
 */
export const ReelSection = memo(function ReelSection({ view }: { view: LibraryFicheView }) {
  const { t } = useTranslation("titleMobile");
  const { pad } = useKitSize();
  const { styles } = useSkin();
  const [near, setNear] = useState(false);
  const [all, setAll] = useState(false);
  const [width, setWidth] = useState(0);
  const mark = useAnimatedRef<Animated.View>();
  const { scrollY } = useOwnPage();
  const { height: screen } = useWindowDimensions();
  useAnimatedReaction(() => {
    if (near || scrollY.value < -1) return false;
    const place = measure(mark);
    return place !== null && place.pageY < screen + AHEAD;
  }, (now) => { if (now && !near) runOnJS(setNear)(true); }, [near, screen, scrollY]);
  const { data, coming } = useReel(view.id, near);
  const height = pad ? 78 : 64;
  const seconds = data?.seconds ?? 0;
  const seen = view.resume?.progress ?? 0;
  const go = useCallback((at: number) => openPlayer({ itemId: view.id, startSeconds: Math.round(at) }), [view.id]);
  // Où le doigt s'est posé. Le ruban ne prend pas le toucher : la place se lit sur la pièce entière. Un lecteur d'écran n'en a pas.
  const finger = useRef<number | null>(null);
  const land = (event: GestureResponderEvent) => { finger.current = event.nativeEvent.locationX; };
  const play = () => {
    const at = finger.current !== null && width > 0 ? Math.min(1, Math.max(0, finger.current / width)) : seen;
    finger.current = null;
    go(at * seconds);
  };

  const colors = data?.colors ?? [];
  const chapters = data?.chapters ?? [];
  const ribbon = colors.length > 0;
  const title = ribbon || coming ? t(view.kind === "Episode" ? "reelEpisode" : "reel") : t("chapters");
  return (
    <Animated.View ref={mark} collapsable={false}>
      {ribbon || coming || chapters.length > 0 ? (
        <Section title={title} note={ribbon || coming ? t("reelHint") : undefined}>
          {ribbon ? (
            <View onTouchStart={land}><Press label={title} scale={1} onPress={play}>
              <View pointerEvents="none" onLayout={(event: LayoutChangeEvent) => setWidth(event.nativeEvent.layout.width)}>
                <ColorRibbon colors={colors} height={height} radius={14} />
                {chapters.slice(1).map((chapter) => <Animated.View key={chapter.seconds} pointerEvents="none" style={[st.tick, { left: `${chapter.at * 100}%` }, styles.fill.bg]} />)}
                {seen > 0 ? <View pointerEvents="none" style={[st.now, { left: `${seen * 100}%` }]} /> : null}
              </View>
            </Press></View>
          ) : coming ? <Bone height={height} radius={14} /> : null}
          {chapters.length > 0 ? (
            <View style={ribbon || coming ? st.chapters : undefined}>
              <Lines>
                {(all ? chapters : chapters.slice(0, FEW)).map((chapter, i) => (
                  <Row
                    key={chapter.seconds} plain title={chapter.name || t("chapter", { number: i + 1 })} value={chapter.clock} onPress={() => go(chapter.seconds)}
                    left={ribbon ? <View style={[st.swatch, { backgroundColor: colors[Math.min(colors.length - 1, Math.round((chapter.at + 0.01) * colors.length))] }]} /> : undefined}
                  />
                ))}
              </Lines>
              {chapters.length > FEW ? <TextLink onPress={() => setAll(!all)}>{all ? t("readLess") : t("allChapters", { count: chapters.length })}</TextLink> : null}
            </View>
          ) : null}
        </Section>
      ) : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  tick: { position: "absolute", top: 0, bottom: 0, width: 2 },
  now: { position: "absolute", top: 0, bottom: 0, width: 3, marginLeft: -1.5, backgroundColor: "#ffffff", boxShadow: "0 0 0 1px rgba(0, 0, 0, 0.3)" },
  chapters: { marginTop: 8 },
  swatch: { width: 34, height: 34, borderRadius: 9 },
});
