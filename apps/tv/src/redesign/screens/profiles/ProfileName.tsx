import { memo, useMemo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { Icon } from "../../icons/Icon";
import { useMotion } from "../../motion/useMotion";
import { cutOf } from "../../text/titleFit";
import { fitTitle } from "../../text/fitTitle";
import { colors, fonts } from "../../theme/tokens";
import { panelWidths } from "./panelLayout";
import type { ProfileTileModel } from "./profilesTypes";

/**
 * Le nom d'un profil au pied de son portrait, et ce qu'il faut savoir avant d'y
 * entrer (son code PIN, un blocage, « Invitée »). Désigné, il grandit : un seul
 * texte, à l'échelle. Un prénom trop long pour sa colonne étroite s'y coupe
 * (« Marie-Antoi… ») et se lit en entier dès qu'on le désigne ; de même, ce qui
 * le suit (« Bloqué jusqu'à 22:15 ») se resserre à la largeur de sa colonne.
 */
const LIT = 128;
const QUIET = 72;
/** Le plus petit corps d'un nom qui se lit du canapé : en dessous, il se coupe. */
const QUIET_FLOOR = 44;
/** L'interligne de la condensée à cette taille, et la hauteur de sa boîte. */
const LEADING = 0.98;
const BOX = 1.2;
const faceOf = (size: number) => ({ large: fonts.display, mid: fonts.displayMid, text: fonts.displayText })[cutOf(size)];
const lineOf = (size: number) => {
  const box = Math.round(size * BOX);
  // L'agrandissement laisse le bas du nom en place.
  const foot = Math.round((box + size * LEADING) / 2);
  return { ...faceOf(size), fontSize: size, lineHeight: box, marginVertical: (size * LEADING - box) / 2, transformOrigin: ["50%", foot, 0] };
};

export const ProfileName = memo(function ProfileName({ model, count, lit, width, hint }: {
  model: ProfileTileModel;
  count: number;
  lit: boolean;
  /** La largeur visible du portrait, à cet instant. */
  width: SharedValue<number>;
  /** « Ouverture de Léa… », quand le serveur tarde : à la place de ce qui suit le nom. */
  hint?: string;
}) {
  const { room, narrow, size, quiet, cut } = useMemo(() => {
    const widths = panelWidths(count);
    const space = Math.min(widths.lit, 1500) - 48;
    const large = fitTitle(model.name, LIT, space);
    const small = fitTitle(model.name, QUIET, widths.quiet - 32);
    return { room: space, narrow: widths.quiet - 24, size: large, quiet: Math.max(QUIET_FLOOR, small), cut: small < QUIET_FLOOR ? widths.quiet - 32 : 0 };
  }, [model.name, count]);
  const grown = useMotion(lit, "panel");
  const place = useAnimatedStyle(() => ({ transform: [{ translateX: (width.value - room) / 2 }] }));
  const ratio = Math.min(1, quiet / size);
  const large = useAnimatedStyle(() => ({
    opacity: cut ? Math.min(1, Math.max(0, grown.value)) : 1,
    transform: [{ scale: ratio + (1 - ratio) * grown.value }],
  }));
  const small = useAnimatedStyle(() => ({ opacity: Math.min(1, Math.max(0, 1 - grown.value)) }));
  return (
    <Animated.View style={[styles.place, { width: room }, place]}>
      {/* Les deux tailles d'un nom coupé partagent leur pied, au-dessus de ce qui suit. */}
      <View style={styles.names}>
        <Animated.Text style={[styles.name, lineOf(size), large]} numberOfLines={1} allowFontScaling={false}>{model.name}</Animated.Text>
        {cut ? (
          <Animated.Text style={[styles.name, styles.cut, lineOf(quiet), { width: cut, left: (room - cut) / 2 }, small]} numberOfLines={1} allowFontScaling={false}>{model.name}</Animated.Text>
        ) : null}
      </View>
      <Fitted narrow={narrow} grown={grown}><Facts model={model} hint={hint} /></Fitted>
    </Animated.View>
  );
});

/** Plus large que sa colonne étroite, une ligne se resserre — et reprend sa taille avec le nom. */
function Fitted({ narrow, grown, children }: { narrow: number; grown: SharedValue<number>; children: ReactNode }) {
  const own = useSharedValue(0);
  const style = useAnimatedStyle(() => {
    const least = own.value > narrow ? narrow / own.value : 1;
    return { transform: [{ scale: least + (1 - least) * Math.min(1, Math.max(0, grown.value)) }] };
  }, [narrow]);
  return (
    <Animated.View onLayout={(event) => { own.value = event.nativeEvent.layout.width; }} style={style}>{children}</Animated.View>
  );
}

function Facts({ model, hint }: { model: ProfileTileModel; hint?: string }) {
  const { t } = useTranslation(["familyTv", "family"]);
  if (hint) return <Fact text={hint} />;
  if (model.lockedLabel) return <Fact lock text={model.lockedLabel} color={colors.warningFg} />;
  if (model.note) return <Fact text={model.note} />;
  if (model.hasPin) return <Fact lock text={t("familyTv:ownPin.title")} />;
  return model.guest ? <Fact text={t("family:kindGuest")} /> : null;
}

function Fact({ lock = false, text, color = "#fff" }: { lock?: boolean; text: string; color?: string }) {
  return (
    <View style={[styles.fact, lock ? styles.locked : null]}>
      {lock ? <Icon name="lock" size={31.2} color={color} filled /> : null}
      <Text style={[styles.factText, { color }]} numberOfLines={1}>{text}</Text>
    </View>
  );
}

const styles = StyleSheet.create({
  place: { position: "absolute", left: 0, bottom: 74, alignItems: "center" },
  names: { alignSelf: "stretch" },
  name: { color: "#fff", textAlign: "center", alignSelf: "stretch" },
  cut: { position: "absolute", bottom: 0, alignSelf: "auto" },
  fact: { flexDirection: "row", alignItems: "center", justifyContent: "center", gap: 10, height: 39.8 },
  locked: { height: 36.92, marginTop: 12 },
  factText: { ...fonts.medium, fontSize: 26, lineHeight: 36.92 },
});
