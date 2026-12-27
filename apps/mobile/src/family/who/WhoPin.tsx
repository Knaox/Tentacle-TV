/**
 * LE CODE d'un profil : son portrait, aux couleurs de sa photo ; quatre points, le pavé. En haut sur un téléphone et une
 * tablette debout, à gauche sur une tablette couchée. Rien n'est comparé ici : le quatrième chiffre part.
 */
import { memo, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { FadeInDown } from "react-native-reanimated";
import { useSafeAreaFrame, useSafeAreaInsets } from "react-native-safe-area-context";
import { GiantTitle, SkinFade, Txt, useKitSize, useSkin } from "@/kit";
import { PinDots } from "./PinDots";
import { PinKeys } from "./PinKeys";
import { Portrait } from "./Portrait";
import type { PinState } from "./useWhoPick";
import { useWhoWords } from "./whoWords";

interface WhoPinProps {
  pin: PinState;
  /** Le code est parti : le serveur juge. */
  busy: boolean;
  onDigit: (digit: string) => void;
  onErase: () => void;
  onBack: () => void;
}

const FADE_AT = [0, 0.55, 1] as const;
const FADE = [0, 0, 1] as const;
/** Ce que prennent le nom, la phrase, les points et leurs écarts. */
const WORDS = 172;

export const WhoPin = memo(function WhoPin({ pin, busy, onDigit, onErase, onBack }: WhoPinProps) {
  const { tile, entry, message, refusals } = pin;
  const { t, message: say } = useWhoWords();
  const { styles } = useSkin();
  const { pad, wide } = useKitSize();
  // Comme les bandes : l'écran entier, barres du système comprises.
  const { width, height } = useSafeAreaFrame();
  const { bottom } = useSafeAreaInsets();
  const picture = wide ? height : Math.round(height * (pad ? 0.46 : 0.4));
  const room = (wide ? height - 80 : height - picture + 30) - bottom - WORDS;
  const key = Math.round(Math.min(pad ? 76 : 70, Math.max(48, (room - 3 * 12) / 4)));
  const words = useMemo(() => ({
    back: t("profilePicker:pin.back"), erase: t("profilePicker:pin.erase"), digit: (digit: string) => t("profilePicker:pin.digit", { digit }),
  }), [t]);
  const said = message ? say(message) : busy ? t("profilePicker:pin.checking") : t("profilePicker:pin.prompt");
  const off = busy || entry.phase === "locked";
  return (
    <Animated.View style={[st.fill, wide && st.beside, styles.fill.bg]}>
      <View style={wide ? { width: width / 2, height } : { height: picture }}>
        <Portrait tile={tile} focus={wide ? CENTER : TOP} room={Math.min(picture, width)} />
        {wide ? null : <SkinFade role="bg" at={FADE_AT} alphas={FADE} style={StyleSheet.absoluteFill} />}
      </View>
      <Animated.View entering={FadeInDown.duration(260)} style={[st.side, !wide && { marginTop: -30, paddingBottom: bottom }]}>
        <View style={st.words}>
          <GiantTitle size="page" max={pad ? 54 : 46} lines={1} center width={wide ? width / 2 - 60 : undefined}>{tile.name}</GiantTitle>
          <Txt center tone={message ? "bad" : "ink2"} accessibilityLiveRegion="polite" style={st.said}>{said}</Txt>
        </View>
        <PinDots count={entry.digits.length} refusals={refusals} label={t("profilePicker:pin.progress", { count: entry.digits.length })} />
        <PinKeys size={key} gap={pad ? 14 : 10} disabled={off} onDigit={onDigit} onErase={onErase} onBack={onBack} words={words} />
      </Animated.View>
    </Animated.View>
  );
});

const TOP = { x: 0.5, y: 0.2 } as const;
const CENTER = { x: 0.5, y: 0.5 } as const;

const st = StyleSheet.create({
  fill: { ...StyleSheet.absoluteFillObject },
  beside: { flexDirection: "row" },
  side: { flex: 1, justifyContent: "center", gap: 22 },
  words: { paddingHorizontal: 24, alignItems: "center" },
  said: { marginTop: 4, minHeight: 23, maxWidth: 420 },
});
