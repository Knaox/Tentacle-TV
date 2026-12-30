import { memo, useEffect, useState } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import type { FamilyProfileColor } from "@tentacle-tv/shared";
import { SoftGradient } from "../../background/SoftGradient";
import { fonts } from "../../theme/tokens";
import { initialOf, profileStops } from "./profileColors";

/**
 * Le portrait d'un profil EN GRAND, bord à bord de son cadre : sa photo
 * Jellyfin, sinon son initiale géante sur le dégradé de sa couleur. Une photo
 * absente (404) ou injoignable laisse la place à l'initiale, jamais à un pan
 * vide ; tant qu'elle se charge, rien ne se peint — ce qui est dessous (le
 * portrait d'avant) reste à l'écran. Un échec se retente UNE fois, un peu plus
 * tard (`ProfileAvatar`, la même règle).
 */

/** Ce qu'il faut pour le peindre — un profil, un compte à inviter, un personnage. */
export interface PortraitSubject {
  id: string;
  name: string;
  color: FamilyProfileColor | null;
  uri?: string;
}

const RETRY_MS = 1_500;

export const ProfilePortrait = memo(function ProfilePortrait({ subject, width, height }: { subject: PortraitSubject; width: number; height: number }) {
  const { name, color, uri } = subject;
  const [failures, setFailures] = useState<{ uri: string; count: number } | null>(null);
  const [attempt, setAttempt] = useState(0);
  useEffect(() => {
    if (!failures || failures.uri !== uri || failures.count > 1) return undefined;
    const timer = setTimeout(() => setAttempt(failures.count), RETRY_MS);
    return () => clearTimeout(timer);
  }, [failures, uri]);
  const failed = !!failures && failures.uri === uri;
  const photo = !!uri && !(failed && failures.count > attempt);
  return (
    <View style={[styles.frame, { width, height }]}>
      {/* L'initiale géante n'est montée que si elle se voit : son dessin pèse autant que la photo. */}
      {!uri || failed ? <Initial name={name} color={color} width={width} height={height} /> : null}
      {photo ? (
        <Image
          key={`${uri}#${attempt}`}
          source={{ uri }}
          resizeMode="cover"
          style={styles.image}
          fadeDuration={0}
          onError={() => setFailures((current) => ({ uri, count: current?.uri === uri ? current.count + 1 : 1 }))}
        />
      ) : null}
    </View>
  );
});

function Initial({ name, color, width, height }: { name: string; color: FamilyProfileColor | null; width: number; height: number }) {
  const [from, to] = profileStops(color);
  const letter = Math.round(Math.min(width, height) * 0.54);
  return (
    <View style={[styles.initialFrame, { backgroundColor: from }]}>
      <SoftGradient width={width} height={height} colors={[from, to]} start={{ x: 0, y: 0 }} end={{ x: 1, y: 1 }} />
      <Text style={[styles.initial, { fontSize: letter, lineHeight: Math.round(letter * 1.2) }]} allowFontScaling={false}>{initialOf(name)}</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  frame: { overflow: "hidden" },
  image: { ...StyleSheet.absoluteFillObject, width: "100%", height: "100%" },
  initialFrame: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center" },
  // Un peu au-dessus du centre : le nom s'écrit au pied du portrait.
  initial: { ...fonts.display, color: "rgba(255, 255, 255, 0.92)", textAlign: "center", marginBottom: "12%" },
});
