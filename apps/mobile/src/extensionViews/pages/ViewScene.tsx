/**
 * CE QUI OUVRE UNE PAGE : un carrousel qu'on glisse, ses couleurs avec lui, ou l'en-tête d'une fiche. L'image prend tout le
 * haut ; sans fond, l'affiche elle-même, floue derrière et nette devant.
 */
import { memo, useEffect, useMemo, useState, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import {
  Button, FilmTitle, INK, Meta, Picture, Pips, Press, Scene, ScenePager, Star, Tag, Txt, useContentWidth, useKitSize, useLooks, useSceneHeight, type SkinFace,
} from "@/kit";
import { useOwnPage } from "@/kit/shell/pageUnder";
import { originOfView, leadsToPage } from "../act/address";
import { iconOf, TAG_TONE } from "../act/looks";
import { useViewScope } from "../act/ViewScope";
import { ActionButton, ActionRound } from "../nodes/ActionButton";
import { markOf } from "../act/looks";
import type { NodeOf, ViewBadge, ViewSlide } from "../types";

export interface SceneFace {
  title: string;
  logo?: string | null;
  eyebrow?: string | null;
  meta: readonly string[];
  badges: readonly ViewBadge[];
  backdrop?: string | null;
  poster?: string | null;
}

interface SceneProps {
  face: SceneFace;
  height: number;
  artStyle?: object;
  origin?: string;
  /** Un titre géant de fiche, ou celui d'une diapositive. */
  max: number;
  waiting?: boolean;
  onOpen?: () => void;
  openLabel?: string;
  bottom?: number;
  children?: ReactNode;
}

/** « ★ 7.6 » dans les précisions : une note, avec son étoile à elle. */
const starOf = (fact: string): string | null => /^★\s*(.+)$/.exec(fact)?.[1] ?? null;

export const PictureScene = memo(function PictureScene({ face, height, artStyle, origin, max, waiting, onOpen, openLabel, bottom, children }: SceneProps) {
  const { pad, wide, width } = useKitSize();
  const top = useSafeAreaInsets().top;
  const room = useContentWidth();
  const { title, logo, eyebrow, meta, badges, backdrop, poster } = face;
  const solo = !backdrop && poster ? poster : null;
  const posterWidth = pad ? Math.min(width * (wide ? 0.27 : 0.3), 320) : (height * 0.42) / 1.5;
  const words = pad && solo ? { maxWidth: room - posterWidth - 40 } : null;
  const star = meta.map(starOf).find(Boolean);
  const facts = meta.filter((fact) => !starOf(fact));
  return (
    <Scene
      picture={backdrop} height={height} artStyle={artStyle} origin={origin} waiting={waiting} bottom={bottom ?? (pad ? 26 : 12)}
      art={solo ? <Animated.View style={StyleSheet.absoluteFill}><Image source={solo} blurRadius={26} contentFit="cover" accessible={false} style={st.blurred} /></Animated.View> : undefined}
    >
      {onOpen ? <Press label={openLabel ?? title} scale={1} onPress={onOpen} style={[st.reach, { height }]} /> : null}
      {solo ? <Picture source={solo} radius={16} name={title} style={[pad ? st.aside : st.front, { width: posterWidth }, !pad && { marginBottom: Math.max(16, top * 0.3) }]} /> : null}
      <View pointerEvents="box-none" style={words}>
        {eyebrow ? <Txt kind="strong" tone="key" lines={2} style={st.eyebrow}>{eyebrow}</Txt> : null}
        <FilmTitle title={title} logo={logo} max={max} lines={2} width={words?.maxWidth ?? (pad ? 680 : undefined)} />
        {facts.length > 0 || star || badges.length > 0 ? (
          <Meta items={facts} style={st.meta}>
            {star ? <Star value={star} /> : null}
            {badges.map((badge) => <Tag key={badge.label} tone={TAG_TONE[badge.tone]} icon={iconOf(badge.icon)}>{badge.label}</Tag>)}
          </Meta>
        ) : null}
        {children}
      </View>
    </Scene>
  );
});

/** L'image reste un peu en arrière quand la page défile. */
export function useDrift() {
  const { scrollY } = useOwnPage();
  return useAnimatedStyle(() => ({ transform: [{ translateY: Math.max(0, scrollY.value) * 0.28 }] }), [scrollY]);
}

export const pictureOfSlide = ({ backdrop, poster }: ViewSlide): string | null => backdrop?.url || poster?.url || null;

interface SlidesProps { node: NodeOf<"carousel">; at: string; onFace: (face: SkinFace) => void }

/** Les titres à la une : on glisse, l'image résiste, la page change de couleurs avec eux. */
export const SlidesScene = memo(function SlidesScene({ node: { slides }, at, onFace }: SlidesProps) {
  const { t } = useTranslation("extensionViews");
  const { pad } = useKitSize();
  const height = useSceneHeight(pad ? "page" : "film");
  const [page, setPage] = useState(0);
  const place = useSharedValue(0);
  const on = Math.min(page, slides.length - 1);
  const asked = useMemo(() => slides.map((slide) => ({ id: pictureOfSlide(slide) ?? "", pictures: pictureOfSlide(slide) ? [pictureOfSlide(slide)!] : [] })), [slides]);
  const known = useLooks(asked);
  const faces = useMemo(() => known ?? slides.map((slide) => ({ ...INK, id: `ink:${slide.id}` })), [known, slides]);
  const face = faces[on];
  useEffect(() => { if (face) onFace(face); }, [face, onFace]);
  return (
    <ScenePager
      items={slides} keyOf={idOf} faces={faces} page={on} onPage={setPage} place={place} height={height}
      render={(slide, artStyle) => <Slide slide={slide} artStyle={artStyle} height={height} at={at} foot={slides.length > 1 ? <View style={st.pips}><Pips count={slides.length} place={place} label={t("slide", { count: slides.length })} /></View> : null} />}
    />
  );
});
const idOf = (slide: ViewSlide) => slide.id;

function Slide({ slide, artStyle, height, at, foot }: { slide: ViewSlide; artStyle: object; height: number; at: string; foot: ReactNode }) {
  const { act, pluginId } = useViewScope();
  const { pad } = useKitSize();
  const { open, subject, title, text, actions } = slide;
  const here = `${at}/${slide.id}`;
  const from = { seed: { title, image: slide.poster?.url, backdrop: slide.backdrop?.url, note: slide.subtitle, badges: slide.badges }, subject };
  const origin = open && leadsToPage(open, subject) ? originOfView({ pluginId, path: open.do.path, state: open.do.params as Record<string, string> }) : undefined;
  const face: SceneFace = { title, logo: slide.logo?.url, eyebrow: slide.eyebrow, meta: slide.subtitle ? [slide.subtitle] : [], badges: slide.badges, backdrop: slide.backdrop?.url, poster: slide.poster?.url };
  return (
    <PictureScene face={face} height={height} artStyle={artStyle} origin={origin} max={pad ? 118 : 92} onOpen={open ? () => act(open, { at: here, from }) : undefined}>
      {pad && text ? <Txt kind="lead" tone="ink2" lines={2} style={st.story}>{text}</Txt> : null}
      <View style={st.actions}>
        {actions.map((action) => (markOf(action) ? <ActionRound key={action.id} action={action} at={here} glass /> : <ActionButton key={action.id} action={action} at={here} from={from} lead glass />))}
        {actions.length === 0 && open ? <Button kind="glass" onPress={() => act(open, { at: here, from })}>{open.label}</Button> : null}
      </View>
      {foot}
    </PictureScene>
  );
}


const st = StyleSheet.create({
  blurred: { position: "absolute", top: -50, left: -50, right: -50, bottom: -50 },
  reach: { position: "absolute", left: 0, right: 0, bottom: 0 },
  front: { alignSelf: "center" },
  aside: { position: "absolute", right: 0, bottom: 4 },
  eyebrow: { marginBottom: 6 },
  meta: { marginTop: 12 },
  story: { maxWidth: 560, marginTop: 12 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 10, marginTop: 16 },
  pips: { marginTop: 18 },
});
