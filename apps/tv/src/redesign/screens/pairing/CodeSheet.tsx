import { memo, useLayoutEffect, useMemo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withSpring } from "react-native-reanimated";
import Svg, { Path } from "react-native-svg";
import { useTranslation } from "react-i18next";
import { qrMatrix, qrSvgPath } from "@tentacle-tv/shared";
import { TV_MOTION } from "@tentacle-tv/theme";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { Icon, type IconName } from "../../icons/Icon";
import { springOf } from "../../motion/motion";
import { useSwap } from "../../motion/useSwap";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { ProfilePortrait, type PortraitSubject } from "../profiles/ProfilePortrait";
import { SHEET_SIZE } from "./MascotScreen";
import type { CodeState } from "./pairingTypes";
import { READABLE } from "../../text/readable";

/**
 * La feuille blanche que la mascotte tient : le QR CODE ; une attente, une
 * alerte, ou l'invitation à demander un nouveau code. Un nouveau code : la
 * feuille se retourne, et le dessin change pendant qu'on la voit par la tranche.
 * Le téléphone a dit oui (`guest`) : elle se retourne sur le portrait du compte.
 */

type Face = { kind: "loading" | "error" | "expired" } | { kind: "qr"; link: string };

const keyOf = (face: Face) => (face.kind === "qr" ? face.link : face.kind);

/** La feuille qui s'en va par la tranche, puis revient de l'autre côté. */
const FLIP = { outMs: 170, inMs: 420 };
const FLY = springOf(TV_MOTION.spring.fly);

export const CodeSheet = memo(function CodeSheet({ code, guest = null }: { code: CodeState; guest?: PortraitSubject | null }) {
  const { status } = code;
  const link = code.status === "active" ? code.qrLink : undefined;
  // La MÊME face tant qu'elle montre la même chose : `useSwap` compare son contenu par identité, et un objet refait à
  // chaque rendu le faisait se reposer sans fin.
  const face = useMemo<Face>(() => (link ? { kind: "qr", link } : { kind: status === "active" ? "loading" : status }), [status, link]);
  const { shown, progress } = useSwap(keyOf(face), face, FLIP.outMs, FLIP.inMs);
  // Elle part par un côté et revient par l'autre : un tour, pas un aller-retour.
  const side = shown === face ? -1 : 1;
  const turned = useSharedValue(0);
  const known = guest !== null;
  useLayoutEffect(() => {
    if (known) turned.value = withSpring(1, FLY);
  }, [known, turned]);
  const front = useAnimatedStyle(() => ({
    transform: [{ perspective: 1800 }, { rotateY: `${side * 90 * (1 - progress.value) + 180 * turned.value}deg` }, { scale: 1 + 0.04 * turned.value }],
  }), [side]);
  const back = useAnimatedStyle(() => ({
    transform: [{ perspective: 1800 }, { rotateY: `${180 * turned.value - 180}deg` }, { scale: 1 + 0.04 * turned.value }],
  }));
  return (
    <View style={styles.fill}>
      <Animated.View style={[styles.face, styles.paper, front]}><Painted face={shown} /></Animated.View>
      {guest ? <Animated.View style={[styles.face, styles.portrait, back]}><ProfilePortrait subject={guest} width={SHEET_SIZE} height={SHEET_SIZE} /></Animated.View> : null}
    </View>
  );
});

const SIGN: Record<"error" | "expired", IconName> = { error: "alert", expired: "refresh" };

function Painted({ face }: { face: Face }) {
  if (face.kind === "qr") return <QrCode link={face.link} />;
  return (
    <View style={styles.center}>
      {face.kind === "loading" ? <ActivitySpinner size="large" color={FOCUS_INK} style={styles.spinner} /> : <Icon name={SIGN[face.kind]} size={210} color={FOCUS_INK} />}
    </View>
  );
}

/** La marge claire de la norme, sans laquelle un téléphone ne trouve pas les repères ; et le bord blanc de la feuille. */
const QUIET = 4;
const EDGE = 5;

function QrCode({ link }: { link: string }) {
  const { t } = useTranslation("pairing");
  const drawn = useMemo(() => {
    const matrix = qrMatrix(link);
    return matrix ? { size: matrix.length + 2 * QUIET, path: qrSvgPath(matrix, QUIET) } : null;
  }, [link]);
  if (!drawn) return null;
  return (
    <View style={styles.qr} {...READABLE} accessibilityLabel={t("tvScanQr")}>
      <Svg width={SHEET_SIZE - 2 * EDGE} height={SHEET_SIZE - 2 * EDGE} viewBox={`0 0 ${drawn.size} ${drawn.size}`}>
        <Path d={drawn.path} fill="#000" />
      </Svg>
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
  face: { ...StyleSheet.absoluteFillObject, borderRadius: 44, borderCurve: "circular", backfaceVisibility: "hidden" },
  // Le QR code tient dans ses marges : seule la feuille du portrait rogne ce qu'elle porte.
  portrait: { overflow: "hidden" },
  paper: { backgroundColor: FOCUS_WHITE },
  center: { flex: 1, alignItems: "center", justifyContent: "center" },
  spinner: { transform: [{ scale: 2.4 }] },
  qr: { padding: EDGE },
});
