import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { FocusFrame } from "../focus/FocusFrame";
import { NATIVE_RING } from "../focus/nativeRing";
import { useFocusProgress } from "../focus/useFocusProgress";
import { pressScale, usePressProgress } from "../motion/pressProgress";
import { TILT_MARK } from "../motion/tilt";
import type { RowPlace } from "../motion/useRowRecede";
import { CornerCover } from "../render/CornerCover";
import { useSkin } from "../skin/SkinProvider";
import { effectOff } from "../render/measuredEffects";
import { FocusSheen } from "./CardFocusDressing";
import { CARD_FOCUS_SCALE } from "./cardFocus";
import { NativeCardFrame } from "./NativeCardFrame";

// Interrupteur de MESURE (lot Lite) : l'app de mesure seulement, jamais l'app livrée.
const FOCUS_SCALE_OFF = effectOff("focusScale");

/**
 * L'image d'une carte et son focus — au REPOS, une seule vue et ce qu'elle
 * contient : ni ombre, ni lueur, ni liseré, ni voisines qui reculent. Une page en
 * porte des dizaines.
 *
 * `clip={false}` : le cadre ne rogne pas ce qu'il contient, une image y porte son
 * arrondi elle-même (`CardPicture`). C'est la règle ; il ne rogne que ce qui ne
 * sait pas s'arrondir (une affiche grisée et son voile), au prix d'une passe hors
 * écran par carte.
 *
 * Au FOCUS : le cadre blanc (`FocusFrame`, à 5 points de l'image). Sur Apple
 * TV, l'image grossit aussi un peu, depuis son CENTRE — la légende, 20 points
 * plus bas, n'a donc pas à bouger —, et une lumière la traverse une fois
 * (`FocusSheen`). OK enfoncé, elle s'enfonce d'un cran.
 *
 * Le cadre ne fait que DESSINER : sur tvOS, un focalisable recouvert par un
 * frère qui dessine n'est plus proposé par la recherche géométrique du focus.
 * Une carte rend donc son cadre DANS sa cible focalisable (`FocusTarget
 * form="card"`), jamais en frère par-dessus elle — et l'inclinaison au pouce
 * d'Apple TV, jouée sur la vue focalisée, emporte l'image et son cadre blanc.
 */
export interface CardFrameProps {
  width: number;
  height: number;
  radius: number;
  focused: boolean;
  /** Sa place dans une rangée : sans effet, les voisines ne reculent plus. */
  place?: RowPlace;
  /** L'appui sur la carte (OK enfoncé), tenu par sa cible (`FocusTarget`) —
   *  à défaut, celui de la cible qui CONTIENT le cadre. */
  press?: SharedValue<number>;
  /** Le ressort du focus, quand la carte le partage avec ce qu'elle dessine
   *  hors du cadre. Sans lui, le cadre a le sien. */
  focusProgress?: SharedValue<number>;
  /** Ce qui ne paraît qu'au focus, DANS l'image : monté avec le focus — rien au repos. */
  focusLayer?: ReactNode;
  /** Sans fond ni reflet : une image qu'on éteint laisse voir la page. */
  bare?: boolean;
  /** Rogner le contenu à l'arrondi (défaut) ; `false` : il porte le sien. */
  clip?: boolean;
  /** La couleur derrière la carte, quand c'est un aplat : au repos, l'image ne se rogne pas, ses coins
   *  se peignent (`CornerCover`), et la carte ne coûte aucune surface au rendu. Au focus, elle se rogne. */
  ground?: string;
  children: ReactNode;
}

/** Android TV : le natif trace le cadre, la carte n'a rien à animer (`NativeCardFrame`). */
export const CardFrame = memo(NATIVE_RING ? NativeCardFrame : AnimatedCardFrame);

function AnimatedCardFrame({ width, height, radius, focused, press, focusProgress, focusLayer, bare = false, clip = true, ground, children }: CardFrameProps) {
  // Partagé, le ressort propre reste au repos (jamais lancé).
  const own = useFocusProgress(focusProgress === undefined && focused);
  const p = focusProgress ?? own;
  const enclosing = usePressProgress();
  const pressed = press ?? enclosing;
  const growth = FOCUS_SCALE_OFF ? 0 : CARD_FOCUS_SCALE - 1;
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + growth * p.value) * pressScale(pressed ? pressed.value : 0) }] }));
  const { bg2 } = useSkin();
  const shape = { width, height, borderRadius: radius, borderCurve: "circular" as const };
  const painted = ground !== undefined && !focused;
  return (
    <Animated.View nativeID={TILT_MARK} style={[shape, lift]}>
      <View style={[painted ? { width, height } : [shape, clip ? styles.clip : null], bare ? null : { backgroundColor: bg2 }]}>
        {children}
        {focused ? focusLayer : null}
        {focused && !bare ? <FocusSheen width={width} height={height} radius={clip ? undefined : radius} /> : null}
        {painted ? <CornerCover radius={radius} color={ground} /> : null}
      </View>
      {focused ? <FocusFrame radius={radius} progress={p} /> : null}
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  clip: { overflow: "hidden" },
});
