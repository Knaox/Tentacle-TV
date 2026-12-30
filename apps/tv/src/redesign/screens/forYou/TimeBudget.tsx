import { memo, useCallback, useEffect, useMemo, useRef } from "react";
import { StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import Animated, { useAnimatedScrollHandler, useSharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { openRowReveal, timeBudgetFirstShown } from "@tentacle-tv/tv-core";
import { CardFrame } from "../../cards/CardFrame";
import { CardPicture } from "../../cards/CardPicture";
import { CardShell } from "../../cards/CardShell";
import { MissingArt } from "../../cards/MediaCard";
import { useCardFocused } from "../../cards/useCardFocused";
import { BrandGradient } from "../../brand/BrandGradient";
import { FocusSection } from "../../focus/FocusSection";
import { FocusTarget } from "../../focus/FocusTarget";
import { useOpenPageAnchor } from "../../openRow/OpenCardPage";
import { PassedSection, useSectionFocus } from "../../openRow/pageSections";
import { PassingCell } from "../../rows/PassingCell";
import { RowHeader } from "../../rows/RowHeader";
import { alpha, FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { fonts, white } from "../../theme/tokens";

/**
 * « COMBIEN DE TEMPS AVEZ-VOUS ? » (artefact « Mue TV », `reco`, `timed`) : une
 * glissière — UNE cible, que GAUCHE et DROITE règlent (tv-core `input/stepper`,
 * tenus par l'intégration) — et, dessous, les affiches du plus court au plus
 * long : celles qui tiennent dans la soirée restent allumées, les autres
 * s'éteignent. Les deux forment UNE section de la page : elles se posent
 * ensemble à l'ancrage.
 *
 * Clés de focus : `time:slider`, `timePick:<index>`. Sections : `section:time`,
 * `section:timePick`.
 */
export const TIME_SLIDER_KEY = "time:slider";
export const TIME_SECTION_KEY = "section:time";
export const TIME_PICK_ROW = "timePick";

export interface TimeBudgetModel {
  title: string;
  hint: string;
  /** « 1 h 40 », « 3 h 50 et + ». */
  time: string;
  /** La part de la barre remplie, 0 à 1. */
  share: number;
  /** « Fini à 6 h 29 ». */
  ends: string;
  /** « 13 titres possibles ». */
  count: string;
  picks: readonly TimePickModel[];
  /** Combien tiennent : les premiers. */
  fits: number;
}

export interface TimePickModel {
  id: string;
  title: string;
  posterUri?: string;
}

const LEFT = TV_STAGE.contentLeft;
const WIDTH = 1920 - LEFT - TV_STAGE.safe.x;
const SLIDER = { height: 132, radius: 26, padX: 26, gap: 40, time: 290, words: 270, bar: 12 } as const;
const POSTER = { width: 124, height: 186, radius: 12, gap: 16, top: 26, off: 0.16 } as const;
const STEP = POSTER.width + POSTER.gap;
/** Les affiches qu'on voit d'un coup, la dernière coupée par le bord. */
const VISIBLE = Math.ceil((1920 - LEFT) / STEP);
const ROW_GAP = 58;
/** La hauteur de la section, écart d'après compris. */
export const TIME_BUDGET_HEIGHT = 72 + SLIDER.height + POSTER.top + POSTER.height + ROW_GAP;

export const TimeBudget = memo(function TimeBudget({ model, rank, onLayout, onPressPick, onLongPressPick }: {
  model: TimeBudgetModel;
  rank: number;
  onLayout?: (event: LayoutChangeEvent) => void;
  onPressPick?: (index: number) => void;
  onLongPressPick?: (index: number) => void;
}) {
  const reveal = openRowReveal(useOpenPageAnchor());
  const onFocus = useSectionFocus(rank);
  return (
    <FocusSection reveal={reveal} style={styles.section} onLayout={onLayout}>
      <PassedSection rank={rank}>
        <RowHeader title={model.title} note={model.hint} inset={LEFT} />
        <FocusSection focusKey={TIME_SECTION_KEY} style={styles.inset}>
          <Slider model={model} onFocus={onFocus} />
        </FocusSection>
        <FocusSection focusKey={`section:${TIME_PICK_ROW}`} rowReveal style={styles.posters}>
          <Posters picks={model.picks} fits={model.fits} onFocus={onFocus} onPress={onPressPick} onLongPress={onLongPressPick} />
        </FocusSection>
      </PassedSection>
    </FocusSection>
  );
});

const NOTHING = () => undefined;

function Slider({ model, onFocus }: { model: TimeBudgetModel; onFocus: (focusKey: string) => void }) {
  const skin = useSkin();
  const focusChange = useCallback((focused: boolean) => {
    if (focused) onFocus(TIME_SLIDER_KEY);
  }, [onFocus]);
  const { onTargetFocusChange } = useCardFocused(TIME_SLIDER_KEY, focusChange);
  return (
    <FocusTarget focusKey={TIME_SLIDER_KEY} form="row" onPress={NOTHING} onFocusChange={onTargetFocusChange} accessibilityLabel={`${model.title} ${model.time}. ${model.ends}, ${model.count}`}>
      {(focused) => (
        <View style={[styles.slider, { backgroundColor: focused ? FOCUS_WHITE : skin.fill }]}>
          <Text style={[styles.time, { color: focused ? FOCUS_INK : skin.ink }]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.5}>{model.time}</Text>
          <View style={[styles.bar, { backgroundColor: focused ? alpha(FOCUS_INK, 0.18) : white(0.26) }]}>
            <View style={[styles.fill, { width: `${model.share * 100}%` }]}><BrandGradient style={styles.gradient} /></View>
          </View>
          <View style={styles.words}>
            <Text style={[styles.ends, { color: focused ? FOCUS_INK : skin.ink }]} numberOfLines={1}>{model.ends}</Text>
            <Text style={[styles.count, { color: focused ? FOCUS_INK_SOFT : skin.ink3 }]} numberOfLines={1}>{model.count}</Text>
          </View>
        </View>
      )}
    </FocusTarget>
  );
}

/** Les affiches. La rangée ne suit le temps que lorsque les titres allumés ne tiennent plus à l'écran. */
const Posters = memo(function Posters({ picks, fits, onFocus, onPress, onLongPress }: {
  picks: readonly TimePickModel[];
  fits: number;
  onFocus: (focusKey: string) => void;
  onPress?: (index: number) => void;
  onLongPress?: (index: number) => void;
}) {
  const track = useRef<Animated.ScrollView>(null);
  // Passées sous la barre repliée, les affiches s'effacent (`PassingCell`).
  const scrollX = useSharedValue(0);
  const onScroll = useAnimatedScrollHandler((event) => {
    scrollX.value = event.contentOffset.x;
  });
  const first = timeBudgetFirstShown(fits, picks.length, VISIBLE);
  const shownFirst = useRef(0);
  useEffect(() => {
    if (first === shownFirst.current) return;
    shownFirst.current = first;
    track.current?.scrollTo({ x: first * STEP, animated: true });
  }, [first]);
  return (
    <Animated.ScrollView ref={track} horizontal onScroll={onScroll} scrollEventThrottle={16} showsHorizontalScrollIndicator={false} style={styles.track} contentContainerStyle={styles.line}>
      {picks.map((pick, index) => (
        <PassingCell key={pick.id} scrollX={scrollX} left={LEFT + index * STEP}>
          <Poster pick={pick} index={index} off={index >= fits} onFocus={onFocus} onPress={onPress} onLongPress={onLongPress} />
        </PassingCell>
      ))}
    </Animated.ScrollView>
  );
});

const Poster = memo(function Poster({ pick, index, off, onFocus, onPress, onLongPress }: {
  pick: TimePickModel;
  index: number;
  off: boolean;
  onFocus: (focusKey: string) => void;
  onPress?: (index: number) => void;
  onLongPress?: (index: number) => void;
}) {
  const focusKey = `${TIME_PICK_ROW}:${index}`;
  const focusChange = useCallback((focused: boolean) => {
    if (focused) onFocus(focusKey);
  }, [onFocus, focusKey]);
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, focusChange);
  const press = useCallback(() => onPress?.(index), [onPress, index]);
  const longPress = useCallback(() => onLongPress?.(index), [onLongPress, index]);
  // Éteinte, l'image seule : le cadre blanc du focus reste entier.
  const face = useMemo(() => ({ ...StyleSheet.absoluteFillObject, opacity: off ? POSTER.off : 1 }), [off]);
  return (
    <CardShell
      focusKey={focusKey}
      width={POSTER.width}
      frameHeight={POSTER.height}
      front={focused}
      onPress={onPress ? press : undefined}
      onLongPress={onLongPress ? longPress : undefined}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={pick.title}
      frame={
        <CardFrame width={POSTER.width} height={POSTER.height} radius={POSTER.radius} focused={focused} bare={off} clip={false}>
          {pick.posterUri ? <CardPicture uri={pick.posterUri} radius={POSTER.radius} opacity={face.opacity} /> : <View needsOffscreenAlphaCompositing={false} style={face}><MissingArt title={pick.title} /></View>}
        </CardFrame>
      }
    />
  );
});

const styles = StyleSheet.create({
  section: { height: TIME_BUDGET_HEIGHT },
  inset: { paddingLeft: LEFT },
  slider: { width: WIDTH, height: SLIDER.height, borderRadius: SLIDER.radius, borderCurve: "circular", paddingHorizontal: SLIDER.padX, flexDirection: "row", alignItems: "center", gap: SLIDER.gap },
  // Chiffres de même largeur : la barre ne bouge pas d'un cran à l'autre.
  time: { ...fonts.display, width: SLIDER.time, fontSize: 84, lineHeight: 101, letterSpacing: 1, fontVariant: ["tabular-nums"] },
  bar: { flex: 1, height: SLIDER.bar, borderRadius: SLIDER.bar / 2, overflow: "hidden" },
  fill: { height: SLIDER.bar },
  gradient: { borderRadius: 3 },
  words: { width: SLIDER.words },
  ends: { ...fonts.semibold, fontSize: 28, lineHeight: 39, textAlign: "right" },
  count: { ...fonts.medium, fontSize: 23, lineHeight: 31, marginTop: 2, textAlign: "right" },
  posters: { marginTop: POSTER.top },
  track: { overflow: "visible", flexGrow: 0 },
  line: { gap: POSTER.gap, paddingLeft: LEFT, paddingRight: TV_STAGE.safe.x },
});
