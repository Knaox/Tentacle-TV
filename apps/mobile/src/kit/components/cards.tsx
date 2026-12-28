import { memo, useCallback, useRef, type RefObject } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import Animated from "react-native-reanimated";

import { haptic } from "@/utils/haptics";
import { Icon } from "../icons/Icon";
import { Txt } from "../text/Txt";
import { useKitSize, useSkin } from "../theme";
import { PictureTag, SeenMark } from "./Badge";
import { Picture, type PictureProps, type PictureSource } from "./Picture";
import { Press } from "./Press";
import { PictureProgress, Progress } from "./Progress";
import type { StillFrame } from "./still";

/** Ce que rend un appui : le cadre de l'image, d'où part l'ouverture de la fiche, et où elle revient. */
export type FromPicture = RefObject<View | null>;

interface CardBase {
  title: string;
  /** La ligne sous le nom : l'année, « 94 % pour vous », « Épisode 3 ». */
  note?: string;
  picture?: PictureSource | null;
  focus?: PictureProps["focus"];
  /** `media:<id>` : l'écran qu'ouvre la carte part de son image, et y revient. */
  origin?: string;
  onPress?: (from: FromPicture) => void;
  /** Le doigt se pose (`Press`). */
  onPressIn?: () => void;
  /** Ouvre la feuille des gestes. */
  onLongPress?: (from: FromPicture) => void;
  /** Ce que VoiceOver ajoute au nom et à la note : « Vu », « Noté 7,6 sur 10 ». */
  spoken?: string;
  /** Le nom de l'appui long pour VoiceOver : « Plus de gestes ». */
  holdLabel?: string;
  hint?: string;
  width?: number;
  style?: StyleProp<ViewStyle>;
}

/** La feuille s'ouvre sous le doigt : la vibration le dit. */
function useCardPress({ onPress, onLongPress }: Pick<CardBase, "onPress" | "onLongPress">) {
  const picture = useRef<View>(null);
  const open = useCallback(() => onPress?.(picture), [onPress]);
  const hold = useCallback(() => {
    haptic("longPress");
    onLongPress?.(picture);
  }, [onLongPress]);
  return { picture, open, hold: onLongPress ? hold : undefined };
}

const spokenOf = (...parts: (string | undefined)[]) => parts.filter(Boolean).join(", ");

export interface PosterCardProps extends CardBase {
  /** La note, écrite (« 7,6 »). */
  rating?: string;
  seen?: boolean;
  /** De 0 à 1 : commencé. */
  progress?: number;
  /** L'affiche seule : une grille serrée. Le nom reste dit par VoiceOver. */
  bare?: boolean;
  /** La couleur de l'affiche, quand on la connaît : posée en l'attendant. */
  tone?: string;
  /** Mise en valeur : l'affiche trouvée par la couleur. */
  marked?: boolean;
}

/** La carte d'affiche : 122 points de large, 150 sur tablette, ou la case d'une grille. */
export const PosterCard = memo(function PosterCard({
  title, note, picture: source, focus, origin, rating, seen, progress, bare, tone, marked, onPress, onPressIn, onLongPress, spoken, holdLabel, hint, width, style,
}: PosterCardProps) {
  const { pad } = useKitSize();
  const { picture, open, hold } = useCardPress({ onPress, onLongPress });
  const wide = width ?? (pad ? 150 : 122);
  return (
    <Press label={spokenOf(title, note, spoken)} hint={hint} onPress={open} onPressIn={onPressIn} onLongPress={hold} holdLabel={holdLabel} style={[{ width: wide }, style]}>
      <Picture ref={picture} source={source} name={title} focus={focus} origin={origin} tone={tone}>
        {rating ? <PictureTag star raised={!!progress}>{rating}</PictureTag> : null}
        {seen ? <SeenMark /> : null}
        {progress ? <PictureProgress value={progress} /> : null}
      </Picture>
      {marked ? <Ring radius={12} /> : null}
      {bare ? null : <CardName title={title} note={note} />}
    </Press>
  );
});

/** Une carte couchée : un épisode, une liste, un décor. */
export const WideCard = memo(function WideCard({
  title, note, picture: source, still, focus, origin, progress, onPress, onPressIn, onLongPress, spoken, holdLabel, hint, width, style,
}: CardBase & { progress?: number; still?: StillFrame | null }) {
  const { pad } = useKitSize();
  const { picture, open, hold } = useCardPress({ onPress, onLongPress });
  return (
    <Press label={spokenOf(title, note, spoken)} hint={hint} onPress={open} onPressIn={onPressIn} onLongPress={hold} holdLabel={holdLabel} style={[{ width: width ?? (pad ? 290 : 236) }, style]}>
      <Picture ref={picture} shape="wide" source={source} still={still} name={title} focus={focus} origin={origin}>
        {progress ? <PictureProgress value={progress} /> : null}
      </Picture>
      <CardName title={title} note={note} />
    </Press>
  );
});

/**
 * « Là où vous en étiez » : l'instant quitté (`still`), sinon l'image du titre, son avancement dessous, le nom et le temps restant. Un appui
 * long ouvre sa feuille. Jamais grisée, jamais sans nom. `current` : le film que montre la scène au-dessus ; `chooses` : un appui choisit la
 * fiche, et seule la choisie porte le bouton de lecture. Sans lui (une recherche, Ma liste), un appui reprend.
 */
export const ResumeCard = memo(function ResumeCard({
  title, note, picture: source, still, stillNear, focus, origin, progress, current, chooses, onPress, onPressIn, onLongPress, spoken, holdLabel, hint, width, style,
}: CardBase & { progress: number; current?: boolean; chooses?: boolean; still?: StillFrame | null; stillNear?: boolean }) {
  const { pad } = useKitSize();
  const { picture, open, hold } = useCardPress({ onPress, onLongPress });
  const disc = pad ? 44 : 38;
  return (
    <Press label={spokenOf(spoken ?? title, note)} state={chooses ? { selected: !!current } : undefined} hint={hint} onPress={open} onPressIn={onPressIn} onLongPress={hold} holdLabel={holdLabel} style={[{ width: width ?? (pad ? 188 : 152) }, style]}>
      <View>
        <Picture ref={picture} shape="wide" radius={14} source={source} still={still} stillNear={stillNear} icon={null} focus={focus} origin={origin}>
          {chooses && !current ? null : (
            <View style={st.center} pointerEvents="none">
              <View style={[st.disc, { width: disc, height: disc, borderRadius: disc / 2 }]}>
                <Icon name="play-fill" size={pad ? 18 : 16} color="#ffffff" />
              </View>
            </View>
          )}
        </Picture>
        {current ? <Ring radius={14} /> : null}
      </View>
      {/* Sous l'image, pas dessus : elle reste entière, et la barre se lit sur une image claire comme sur une sombre. */}
      <Progress value={progress} height={3} style={st.resumeBar} />
      <Txt kind="card" lines={1} style={st.resumeName}>{title}</Txt>
      <Txt kind="cardNote" tone="ink2" lines={1}>{note}</Txt>
    </Press>
  );
});

function CardName({ title, note }: { title: string; note?: string }) {
  return (
    <>
      <Txt kind="card" lines={1} style={st.name}>{title}</Txt>
      {note ? <Txt kind="cardNote" tone="ink3" lines={1}>{note}</Txt> : null}
    </>
  );
}

/** Le liseré vif d'une carte choisie, détaché d'elle : il l'entoure sans la recouvrir. */
export function Ring({ radius, gap = 2 }: { radius: number; gap?: number }) {
  const { styles } = useSkin();
  const out = -(gap + 2);
  return <Animated.View pointerEvents="none" style={[st.ring, { top: out, left: out, right: out, bottom: out, borderRadius: radius + gap + 2 }, styles.edge.key]} />;
}

const st = StyleSheet.create({
  name: { marginTop: 8 },
  resumeBar: { marginTop: 8 },
  resumeName: { marginTop: 6, fontFamily: "Figtree-W650" },
  center: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center" },
  disc: { alignItems: "center", justifyContent: "center", backgroundColor: "rgba(18, 18, 18, 0.62)" },
  ring: { position: "absolute", borderWidth: 2 },
});
