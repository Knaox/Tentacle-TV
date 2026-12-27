/**
 * LES BIBLIOTHÈQUES DU COMPTE, par leur nom, en grand, sur une ligne : c'est le titre de la page et c'est ce qui en change.
 * Le nom choisi est à l'encre, les autres attendent ; la ligne suit le doigt quand le mur glisse d'une bibliothèque à l'autre.
 */
import { memo, useCallback, useEffect, useMemo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { interpolate, scrollTo, useAnimatedReaction, useAnimatedRef, useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Press, useContentWidth, useKitSize, useSkin } from "@/kit";
import { TITLE_FAMILY } from "@/kit/text/type";
import { layoutNames, type NameLine, type PlacedName } from "./names";

export interface LibraryChoice {
  id: string;
  name: string;
  kind?: string | null;
}

interface LibraryNamesProps {
  libraries: readonly LibraryChoice[];
  line: NameLine;
  /** La bibliothèque sous le doigt : 1,4 est entre la deuxième et la troisième. */
  place: SharedValue<number>;
  /** Celle qui est ouverte. */
  chosen: number;
  margins: { left: number; right: number };
  onPick: (index: number) => void;
}

/** Le temps de lire les noms avant que la ligne ne revienne. */
const LINGER_MS = 2600;
/** La hauteur de la ligne : la boîte d'un nom, accents compris. */
export const NAMES_HEIGHT = 54;

export const LibraryNames = memo(function LibraryNames({ libraries, line, place, chosen, margins, onPick }: LibraryNamesProps) {
  const { t } = useTranslation("common");
  const ref = useAnimatedRef<Animated.ScrollView>();
  const { names, rests } = line;
  const steps = rests.map((_, i) => i);
  const last = names[names.length - 1];
  useAnimatedReaction(() => place.value, (now, was) => {
    if (was === null || now === was || steps.length < 2) return;
    scrollTo(ref, interpolate(now, steps, rests, "clamp"), 0, false);
  }, [rests]);
  // On a parcouru les noms sans en choisir : la ligne revient au sien, sinon rien ne dirait plus où l'on est.
  const waiting = useRef<ReturnType<typeof setTimeout> | undefined>(undefined);
  const stay = useCallback(() => clearTimeout(waiting.current), []);
  const home = useCallback(() => {
    clearTimeout(waiting.current);
    waiting.current = setTimeout(() => ref.current?.scrollTo({ x: rests[chosen] ?? 0, animated: true }), LINGER_MS);
  }, [ref, rests, chosen]);
  useEffect(() => stay, [stay, chosen]);
  return (
    <Animated.ScrollView
      ref={ref} onScrollBeginDrag={stay} onScrollEndDrag={home} onMomentumScrollEnd={home} horizontal showsHorizontalScrollIndicator={false} accessibilityRole="tablist" accessibilityLabel={t("librariesTitle")}
      contentOffset={{ x: rests[chosen] ?? 0, y: 0 }} style={st.line}
      contentContainerStyle={{ paddingLeft: margins.left, paddingRight: margins.right, width: last.x + last.width + margins.left + margins.right }}
    >
      {libraries.map((library, i) => (
        <Name key={library.id} index={i} label={library.name} at={names[i]} place={place} on={i === chosen} alone={libraries.length < 2} left={margins.left} onPick={onPick} />
      ))}
    </Animated.ScrollView>
  );
});

function Name({ index, label, at, place, on, alone, left, onPick }: {
  index: number; label: string; at: PlacedName; place: SharedValue<number>; on: boolean; alone: boolean; left: number; onPick: (index: number) => void;
}) {
  const { styles } = useSkin();
  const lit = useAnimatedStyle(() => ({ opacity: interpolate(Math.abs(place.value - index), [0, 1], [1, WAITING], "clamp") }), [index]);
  const several = at.lines.length > 1;
  const text = (
    <Animated.View style={lit}>
      {at.lines.map((line) => (
        <Animated.Text
          key={line} allowFontScaling={false} numberOfLines={1}
          style={[several ? st.half : st.name, { width: at.width + 2, fontSize: at.size, fontFamily: TITLE_FAMILY[at.cut] }, styles.text.ink]}
        >
          {line}
        </Animated.Text>
      ))}
    </Animated.View>
  );
  const box = [st.box, { left: left + at.x, width: at.width }];
  if (alone) return <View style={box} accessible accessibilityRole="header" accessibilityLabel={label}>{text}</View>;
  return <Press role="tab" state={{ selected: on }} label={label} onPress={() => onPick(index)} hitSlop={SLOP} style={box}>{text}</Press>;
}

/** Une bibliothèque ouverte d'ailleurs : son nom, seul, de la même main que dans l'onglet. */
export const LoneName = memo(function LoneName({ library }: { library: LibraryChoice }) {
  const { unit } = useKitSize();
  const room = useContentWidth();
  const place = useSharedValue(0);
  const [at] = useMemo(() => layoutNames([library.name], room, unit).names, [library.name, room, unit]);
  return <View style={st.line}><Name index={0} label={library.name} at={at} place={place} on alone left={0} onPick={nothing} /></View>;
});
const nothing = () => undefined;

/** Un nom qui attend : assez pâle pour ne pas disputer le titre, assez franc pour se lire (3:1, un très grand texte). */
const WAITING = 0.5;
const SLOP = { left: 9, right: 9 };

const st = StyleSheet.create({
  line: { height: NAMES_HEIGHT, flexGrow: 0 },
  box: { position: "absolute", top: 0, height: NAMES_HEIGHT, justifyContent: "flex-end" },
  name: { lineHeight: NAMES_HEIGHT, includeFontPadding: false },
  half: { lineHeight: NAMES_HEIGHT / 2, includeFontPadding: false },
});
