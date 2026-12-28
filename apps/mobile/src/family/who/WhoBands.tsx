/**
 * TOUS LES PROFILS, bord à bord : empilés sur un téléphone, côte à côte sur une tablette. Toucher un visage l'OUVRE : ses
 * voisins s'écartent, son portrait grandit de sa bande jusqu'à l'écran entier. Rien ne se remet en page en route : le
 * portrait plein écran est là, rétréci au pixel sur sa bande, et ne fait que revenir à sa taille.
 */
import { memo, useEffect, useMemo, useRef, useState } from "react";
import { ScrollView, StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useSafeAreaFrame, useSafeAreaInsets } from "react-native-safe-area-context";
import type { WhoTile } from "@tentacle-tv/core/generated/WhoTile";
import { useKitSize } from "@/kit";
import { springTo } from "@/kit/motion";
import { BandLabel } from "./BandLabel";
import { Portrait } from "./Portrait";
import { FOCUS, bandsOf, shrinkTo, type Box } from "./bands";
import { WhoBand } from "./WhoBand";

interface WhoBandsProps {
  tiles: readonly WhoTile[];
  /** Le profil qui s'ouvre. */
  chosen: WhoTile | null;
  /** Il met du temps à s'ouvrir : on le dit. */
  slow: boolean;
  /** Ce que le pied de l'écran prend (la case, les gestes) : les bandes s'arrêtent avant. */
  foot: number;
  /** Le bord bas du téléphone, quand aucune barre ne le couvre : le dernier nom s'en écarte. */
  bottom: number;
  /** La croix est dans le coin : le premier nom s'arrête avant elle. */
  cornered?: boolean;
  onPick: (tile: WhoTile) => void;
}

/** L'initiale d'un profil sans photo, dans sa bande : à droite du nom, jamais dessous. En part de la largeur. */
const INITIAL_ASIDE = 0.26;
/** La croix et son bord. */
const CORNER = 56;

export const WhoBands = memo(function WhoBands({ tiles, chosen, slow, foot, bottom, cornered, onPick }: WhoBandsProps) {
  // L'app va d'un bord à l'autre ; la fenêtre, sur Android, ne compte pas les barres du système.
  const { width, height } = useSafeAreaFrame();
  const { pad } = useKitSize();
  const { top } = useSafeAreaInsets();
  const screen = useMemo(() => ({ width, height: height - foot }), [width, height, foot]);
  // Le pied s'en va quand un profil s'ouvre : les voisins sortent de l'écran entier, pas de la place des bandes.
  const whole = useMemo(() => ({ width, height }), [width, height]);
  const bands = useMemo(() => bandsOf(tiles.length, screen, pad, top), [tiles.length, screen, pad, top]);
  const focus = pad ? FOCUS.column : FOCUS.band;
  const aside = pad ? 0 : width * INITIAL_ASIDE;
  const scrolls = bands.length > (pad ? screen.width : screen.height) + 1;
  const offset = useRef(0);
  // L'ouverture part de là où la bande SE VOIT au moment du choix, défilement compris.
  const [from, setFrom] = useState(0);
  const grown = useSharedValue(0);
  const index = chosen ? tiles.findIndex((tile) => tile.id === chosen.id) : -1;
  useEffect(() => {
    if (index >= 0) setFrom(offset.current);
    grown.value = springTo(index >= 0 ? 1 : 0, index >= 0 ? "open" : "close");
  }, [index, grown]);

  const start = index >= 0 ? shifted(bands.boxes[index], from, pad) : null;
  return (
    <View style={st.fill}>
      <ScrollView
        horizontal={pad} scrollEnabled={scrolls && !chosen} bounces={false} showsVerticalScrollIndicator={false} showsHorizontalScrollIndicator={false}
        scrollEventThrottle={16} onScroll={({ nativeEvent: { contentOffset } }) => { offset.current = pad ? contentOffset.x : contentOffset.y; }}
        contentContainerStyle={pad ? { width: bands.length, height: screen.height } : { width: screen.width, height: bands.length }}
        style={[st.stage, { height: screen.height }]}
      >
        {tiles.map((tile, i) => (
          <Aside key={tile.id} grown={grown} away={start && i !== index ? awayOf(start, i < index, pad, whole) : 0} across={pad} front={i !== index} box={bands.boxes[i]}>
            <WhoBand tile={tile} focus={focus} aside={aside} disabled={chosen !== null} onPick={onPick}>
              <BandLabel tile={tile} pad={pad} width={bands.boxes[i].width - (cornered && !pad && i === 0 ? CORNER : 0)} bottom={pad || i === tiles.length - 1 ? bottom : 0} />
            </WhoBand>
          </Aside>
        ))}
        {chosen && start ? (
          <Winner tile={chosen} grown={grown} box={start} screen={whole} pad={pad} slow={slow} at={from} bottom={bottom} aside={aside} />
        ) : null}
      </ScrollView>
    </View>
  );
});

const shifted = (box: Box, by: number, pad: boolean): Box => (pad ? { ...box, x: box.x - by } : { ...box, y: box.y - by });

/** De combien un voisin s'écarte pour sortir de l'écran. */
function awayOf(start: Box, before: boolean, pad: boolean, screen: { width: number; height: number }): number {
  if (pad) return before ? -start.x : screen.width - (start.x + start.width);
  return before ? -start.y : screen.height - (start.y + start.height);
}

/** Une bande à sa place ; quand un voisin s'ouvre, elle s'en va de son côté, d'un bloc. */
function Aside({ grown, away, across, front, box, children }: { grown: SharedValue<number>; away: number; across: boolean; front: boolean; box: Box; children: React.ReactNode }) {
  const move = useAnimatedStyle(() => {
    const by = away * grown.value;
    return { transform: [across ? { translateX: by } : { translateY: by }] };
  }, [away, across]);
  return <Animated.View style={[st.band, { left: box.x, top: box.y, width: box.width, height: box.height, zIndex: front ? 2 : 0 }, move]}>{children}</Animated.View>;
}

/** Le portrait choisi, plein écran, entre sa bande et ses voisins. */
function Winner({ tile, grown, box, screen, pad, slow, at, bottom, aside }: {
  tile: WhoTile; grown: SharedValue<number>; box: Box; screen: { width: number; height: number }; pad: boolean; slow: boolean; at: number; bottom: number; aside: number;
}) {
  const focus = pad ? FOCUS.column : FOCUS.band;
  const { scale, x, y } = shrinkTo(box, screen, focus);
  const grow = useAnimatedStyle(() => {
    const left = 1 - grown.value;
    return { transform: [{ translateX: x * left }, { translateY: y * left }, { scale: scale + (1 - scale) * grown.value }] };
  }, [scale, x, y]);
  // Son initiale, à côté du nom dans la bande, gagne le centre : là où le code la montre.
  const initial = useAnimatedStyle(() => ({ transform: [{ translateX: (aside / scale) * (1 - grown.value) }] }), [aside, scale]);
  // Son nom descend avec le bord de sa bande, jusqu'au pied de l'écran.
  const name = useAnimatedStyle(() => {
    const left = 1 - grown.value;
    return { transform: [{ translateX: (box.x + box.width / 2 - screen.width / 2) * left * (pad ? 1 : 0) }, { translateY: (box.y + box.height - screen.height) * left }] };
  }, [box, screen, pad]);
  const place = pad ? { left: at, top: 0 } : { left: 0, top: at };
  return (
    <>
      <Animated.View pointerEvents="none" style={[st.winner, place, screen, grow]}>
        <Portrait tile={tile} focus={focus} room={Math.min(screen.width, screen.height)} place={initial} />
      </Animated.View>
      <Animated.View pointerEvents="none" style={[st.winnerName, place, screen, name]}>
        <BandLabel tile={tile} pad={pad} width={box.width} bottom={bottom} busy={slow} />
      </Animated.View>
    </>
  );
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  stage: { flexGrow: 0, overflow: "visible" },
  band: { position: "absolute", overflow: "hidden" },
  winner: { position: "absolute", zIndex: 1 },
  winnerName: { position: "absolute", zIndex: 3, justifyContent: "flex-end" },
});
