import { memo, useEffect, useState } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Svg, { Circle, Defs, LinearGradient, Stop } from "react-native-svg";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { fonts } from "../../theme/tokens";
import { initialOf, profileStops } from "./profileColors";

/**
 * Le rond d'un profil : son portrait Jellyfin quand il en a un, sinon son
 * initiale blanche sur le dégradé de sa couleur. Un portrait absent (404) ou
 * injoignable laisse la place à l'initiale, jamais à un cercle vide. L'image
 * porte son arrondi, sans fond ni cadre qui la rogne. Un échec se retente UNE
 * fois, un peu plus tard : un proxy lent au moment de l'ouverture ne doit pas
 * garder la photo cachée tant que l'écran reste monté.
 */
export const ProfileAvatar = memo(function ProfileAvatar({ name, color, uri, size }: {
  name: string;
  color: FamilyProfileColor | null;
  uri?: string;
  size: number;
}) {
  const [failed, setFailed] = useState<{ uri: string; attempts: number } | null>(null);
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!failed || failed.uri !== uri || failed.attempts > 1) return undefined;
    const timer = setTimeout(() => setAttempt(failed.attempts), AVATAR_RETRY_MS);
    return () => clearTimeout(timer);
  }, [failed, uri]);
  const hidden = !!failed && failed.uri === uri && failed.attempts > attempt;
  const [from, to] = profileStops(color);
  const initial = !uri || (!!failed && failed.uri === uri);
  return (
    <View style={{ width: size, height: size }}>
      {initial ? (
        <View style={styles.center}>
          <Svg width={size} height={size} style={StyleSheet.absoluteFill}>
            <Defs>
              <LinearGradient id="tone" x1="0" y1="0" x2="1" y2="1">
                <Stop offset="0" stopColor={from} />
                <Stop offset="1" stopColor={to} />
              </LinearGradient>
            </Defs>
            <Circle cx={size / 2} cy={size / 2} r={size / 2} fill="url(#tone)" />
          </Svg>
          <Text style={[styles.initial, { fontSize: size * 0.42, lineHeight: size * 0.5 }]}>{initialOf(name)}</Text>
        </View>
      ) : null}
      {uri && !hidden ? (
        <Image
          key={attempt}
          source={{ uri }}
          style={[styles.photo, { width: size, height: size, borderRadius: size / 2 }]}
          // Android : décodé à la taille du rond. Le portrait se demande une seule fois, à la hauteur de l'écran (4,6 Mo
          // décodé), et la barre le garde monté sur toutes les pages. Sans effet sur Apple TV.
          resizeMethod="resize"
          fadeDuration={0}
          onError={() => setFailed((current) => ({ uri, attempts: current?.uri === uri ? current.attempts + 1 : 1 }))}
        />
      ) : null}
    </View>
  );
});

/** Le délai avant de retenter un portrait qui n'a pas pu se lire. */
const AVATAR_RETRY_MS = 1_500;

const styles = StyleSheet.create({
  center: { flex: 1, alignItems: "center", justifyContent: "center" },
  photo: { ...StyleSheet.absoluteFillObject, borderCurve: "circular" },
  initial: { ...fonts.extrabold, color: "#fff" },
});
