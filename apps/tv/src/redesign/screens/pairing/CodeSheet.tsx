import { memo, useMemo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import Svg, { Path, SvgXml } from "react-native-svg";
import { useTranslation } from "react-i18next";
import { qrMatrix, qrSvgPath } from "@tentacle-tv/shared";
import { TV_MOTION } from "@tentacle-tv/theme";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { Icon } from "../../icons/Icon";
import { useSwap } from "../../motion/useSwap";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { fitTitle } from "../../text/fitTitle";
import { colors, fonts } from "../../theme/tokens";
import { MASCOT_PLAY } from "./mascotArt.generated";
import { SHEET_SIZE } from "./MascotScreen";
import type { CodeState } from "./pairingTypes";

/**
 * Ce que la mascotte tient : le QR CODE quand il mène quelque part (`qrLink`),
 * sinon le code lui-même, en très grand ; une attente, une alerte, ou le
 * triangle de lecture de la marque avant qu'on ait rien demandé. Un nouveau
 * code : la feuille se retourne, et le code change pendant qu'on la voit par la
 * tranche.
 */

type Face =
  | { kind: "play" | "loading" | "error" }
  | { kind: "qr"; link: string; faded: boolean }
  | { kind: "code"; code: string; faded: boolean };

function faceOf(status: CodeState["status"] | undefined, digits: string | undefined, link: string | undefined): Face {
  if (!status) return { kind: "play" };
  if (status === "loading" || status === "error") return { kind: status };
  if (link) return { kind: "qr", link, faded: false };
  return { kind: "code", code: digits ?? "····", faded: status === "expired" };
}

const keyOf = (face: Face) => (face.kind === "qr" ? face.link : face.kind === "code" ? `${face.code}|${face.faded}` : face.kind);

export const CodeSheet = memo(function CodeSheet({ code }: { code: CodeState | null }) {
  const status = code?.status;
  const digits = code?.status === "active" || code?.status === "expired" ? code.code : undefined;
  const link = code?.status === "active" ? code.qrLink : undefined;
  // La MÊME face tant qu'elle montre la même chose : `useSwap` compare son contenu par identité, et un objet refait à
  // chaque rendu le faisait se reposer sans fin. Le compte à rebours, lui, ne la touche pas.
  const face = useMemo(() => faceOf(status, digits, link), [status, digits, link]);
  const { shown, progress } = useSwap(keyOf(face), face, TV_MOTION.reveal.outMs, TV_MOTION.reveal.inMs);
  const turn = useAnimatedStyle(() => ({
    opacity: Math.min(1, progress.value * 4),
    transform: [{ perspective: 1800 }, { rotateY: `${90 * (1 - progress.value)}deg` }],
  }));
  return <Animated.View style={[styles.fill, turn]}><Painted face={shown} /></Animated.View>;
});

function Painted({ face }: { face: Face }) {
  switch (face.kind) {
    case "loading":
      return <View style={styles.center}><ActivitySpinner size="large" color={colors.text} style={styles.spinner} /></View>;
    case "error":
      return <View style={styles.center}><Icon name="alert" size={210} color={colors.warningFg} /></View>;
    case "play":
      return <SvgXml xml={MASCOT_PLAY} width={SHEET_SIZE} height={SHEET_SIZE} />;
    case "qr":
      return <QrCode link={face.link} />;
    case "code":
      return <Digits code={face.code} faded={face.faded} />;
  }
}

/** La marge claire de la norme, sans laquelle un téléphone ne trouve pas les repères. */
const QUIET = 4;

function QrCode({ link }: { link: string }) {
  const { t } = useTranslation("pairing");
  const drawn = useMemo(() => {
    const matrix = qrMatrix(link);
    return matrix ? { size: matrix.length + 2 * QUIET, path: qrSvgPath(matrix, QUIET) } : null;
  }, [link]);
  if (!drawn) return null;
  return (
    <View style={styles.paper} accessible accessibilityLabel={t("tvScanQr")}>
      <Svg width={SHEET_SIZE} height={SHEET_SIZE} viewBox={`0 0 ${drawn.size} ${drawn.size}`}>
        <Path d={drawn.path} fill="#000" />
      </Svg>
    </View>
  );
}

/** Le code en très grand : sur une ligne, sur deux au-delà de quatre signes. */
function Digits({ code, faded }: { code: string; faded: boolean }) {
  const half = Math.ceil(code.length / 2);
  const lines = code.length > 4 ? [code.slice(0, half), code.slice(half)] : [code];
  const size = Math.min(...lines.map((line) => fitTitle(line, lines.length > 1 ? 230 : 280, SHEET_SIZE - 90)));
  return (
    <View style={[styles.paper, styles.center]} accessible accessibilityLabel={code.split("").join(" ")}>
      {lines.map((line, index) => (
        <Text key={index} style={[styles.digits, { fontSize: size, lineHeight: size }, faded ? styles.faded : null]} allowFontScaling={false}>{line}</Text>
      ))}
    </View>
  );
}

const styles = StyleSheet.create({
  fill: { flex: 1 },
  center: { flex: 1, alignItems: "center", justifyContent: "center" },
  spinner: { transform: [{ scale: 2.4 }] },
  paper: { flex: 1, borderRadius: 44, backgroundColor: FOCUS_WHITE, overflow: "hidden" },
  digits: { ...fonts.display, color: FOCUS_INK, letterSpacing: 6, textAlign: "center" },
  faded: { opacity: 0.28 },
});
