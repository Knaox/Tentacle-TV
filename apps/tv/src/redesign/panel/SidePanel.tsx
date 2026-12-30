import { Children, cloneElement, isValidElement, memo, type ReactElement, type ReactNode } from "react";
import { ScrollView, StyleSheet, Text, View, type ScrollViewProps } from "react-native";
import Animated, { useAnimatedReaction, useAnimatedStyle, useSharedValue, withTiming } from "react-native-reanimated";
import { GlassSurface } from "../glass/GlassSurface";
import { useCoversPage } from "../motion/pageDepth";
import { Rise, RiseGroup } from "../motion/rise";
import { useEntrance } from "../motion/useMotion";
import { RENDER } from "../render/renderProfile";
import { BRAND_SKIN, OVERLAY_VEIL, type Skin } from "../skin/skin";
import { SkinProvider, useSkin } from "../skin/SkinProvider";
import { fonts, text } from "../theme/tokens";

/**
 * LE VOLET : tout ce qui se pose par-dessus une page — actions, filtres, tri,
 * choix, pistes, épisodes, saisons. À droite, 720 points, du verre sur Apple TV
 * et un panneau plein sur Android TV ; un voile assombrit la page derrière.
 *
 * Il DESSINE seulement : la `Modal`, le focus piégé, le Retour et la sortie
 * restent à qui le monte (`motion/FadingModal`, le lecteur). `children` occupe
 * la hauteur restante : à lui de défiler (`ScrollView`) s'il déborde. `skin` :
 * la peau du titre concerné, ou le graphite du lecteur ; sans elle, celle du thème,
 * comme la barre.
 *
 * Il glisse depuis la droite à son montage, sur le ressort des panneaux ; son
 * contenu le suit ligne à ligne, l'en-tête d'abord, et la page recule derrière
 * (`PageBody`). Son verre ne s'allume qu'une fois entier à l'écran (`cover`). Les lignes sont celles du `ScrollView` posé directement dans le
 * volet ; un contenu composé autrement suit d'un bloc. Android TV : le glissement seul. Aucune découpe : le verre
 * natif s'arrondit seul, et un masque d'arrondi coûtait une surface de sa
 * taille tant qu'il était ouvert.
 */
export interface SidePanelProps {
  title?: string;
  note?: string;
  /** À la place du titre : un en-tête à soi (l'affiche d'un film et son nom). */
  header?: ReactNode;
  skin?: Skin;
  children: ReactNode;
}

export const SIDE_PANEL = { width: 720, inset: 24, radius: 44, padX: 32, padTop: 44, padBottom: 40 } as const;
/** La largeur offerte au contenu du volet. */
export const SIDE_PANEL_INNER = SIDE_PANEL.width - 2 * SIDE_PANEL.padX;

/** D'où il vient : du bord de l'écran, ou presque — jamais transparent en route. */
const SLIDE = RENDER.travel ? 560 : SIDE_PANEL.width + SIDE_PANEL.inset;

export const SidePanel = memo(function SidePanel({ skin, ...props }: SidePanelProps) {
  return <SkinProvider skin={skin ?? BRAND_SKIN}><Panel {...props} /></SkinProvider>;
});

function Panel({ title, note, header, children }: Omit<SidePanelProps, "skin">) {
  const skin = useSkin();
  useCoversPage();
  const come = useEntrance("sidePanel");
  const shade = useEntrance("sideVeil");
  const veil = useAnimatedStyle(() => ({ opacity: shade.value }));
  const cover = useSharedValue(1);
  useAnimatedReaction(
    () => come.value >= WHOLE,
    (whole, before) => {
      if (whole && !before) cover.value = withTiming(0, { duration: UNCOVER_MS });
    },
    [come],
  );
  const body = useAnimatedStyle(() => ({ transform: [{ translateX: SLIDE * (1 - come.value) }] }));
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <Animated.View pointerEvents="none" style={[StyleSheet.absoluteFill, styles.veil, veil]} />
      <Animated.View style={[styles.place, body]}>
        <GlassSurface radius={SIDE_PANEL.radius} tone="strong" cover={cover} style={styles.panel}>
          <RiseGroup delayMs={0} dy={0} dx={90} stepMs={40}>
            <Rise index={0}>
              {header ?? (title ? (
                <View style={styles.header}>
                  <Text style={[text.d2, { color: skin.ink }]} numberOfLines={2}>{title}</Text>
                  {note ? <Text style={[styles.note, { color: skin.ink3 }]}>{note}</Text> : null}
                </View>
              ) : null)}
            </Rise>
            {linesOf(children, header || title ? 1 : 0) ?? <Rise index={1} style={styles.body}>{children}</Rise>}
          </RiseGroup>
        </GlassSurface>
      </Animated.View>
    </View>
  );
}

/** Passé là, le volet est entier à l'écran : son verre peut s'allumer, il ne changera plus de taille. */
const WHOLE = 1 - SIDE_PANEL.inset / SLIDE;
const UNCOVER_MS = 140;

/** Le tour de chaque ligne, en pas de 40 ms : 0, 40, 70, puis 100 ms pour toutes les autres (`.vb > *`). */
const TURNS = [0, 1, 1.75, 2.5] as const;

/**
 * Les lignes d'un contenu qui défile, chacune à son tour. L'enveloppe porte la
 * clé de SA ligne, jamais son rang : une ligne qui paraît au-dessus (la note, un
 * bouton) ne remonte pas les suivantes, et le focus reste où il est.
 */
function linesOf(children: ReactNode, first: number): ReactNode {
  if (!RENDER.travel || !isValidElement(children) || children.type !== ScrollView) return null;
  const scroll = children as ReactElement<ScrollViewProps>;
  const lines = Children.toArray(scroll.props.children).map((line, i) => (
    <Rise key={isValidElement(line) ? line.key : `text:${i}`} index={TURNS[Math.min(first + i, TURNS.length - 1)]}>{line}</Rise>
  ));
  return cloneElement(scroll, { children: lines });
}

const styles = StyleSheet.create({
  veil: { backgroundColor: OVERLAY_VEIL },
  place: { position: "absolute", right: SIDE_PANEL.inset, top: SIDE_PANEL.inset, bottom: SIDE_PANEL.inset, width: SIDE_PANEL.width },
  panel: {
    flex: 1,
    paddingHorizontal: SIDE_PANEL.padX,
    paddingTop: SIDE_PANEL.padTop,
    paddingBottom: SIDE_PANEL.padBottom,
  },
  // L'en-tête de l'artefact fait 104,25 (60,75 + 8 + 35,5) ; iOS pose le titre un point plus bas et la note un
  // point plus haut : on les rapproche, et la liste commence exactement où il faut.
  header: { paddingHorizontal: 20, marginTop: -1, marginBottom: 27.25 },
  note: { ...fonts.medium, fontSize: 25, lineHeight: 35, marginTop: 9 },
  body: { flex: 1 },
});
