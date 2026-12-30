import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { PAIRING_CODE_SECTION, PAIRING_LANGUAGE_KEY, PAIRING_MANUAL_KEY, PAIRING_NEW_CODE_KEY, PAIRING_WAYS_SECTION } from "@tentacle-tv/tv-core";
import { Chip } from "../../controls/Chip";
import { RoundButton } from "../../controls/RoundButton";
import { FocusSection } from "../../focus/FocusSection";
import { Icon } from "../../icons/Icon";
import { Rise } from "../../motion/rise";
import { alpha } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { raised } from "../shared/typeset";
import { CodeDigits } from "./CodeDigits";
import { JOIN_WIDTH, JoinColumn } from "./JoinColumn";
import type { CodeOrigin, CodeState, PairingLanguage } from "./pairingTypes";
import { isPairingCode } from "./readable";

/**
 * L'écran du QR code, le premier de l'app — le code du relais comme celui d'un
 * serveur connu. À gauche, ce qu'on fait avec son téléphone, en trois gestes ;
 * le chemin sans appareil photo et le code en clair ; les autres chemins ; d'où
 * vient le code. La mascotte, à droite, tient le QR code (`PairingView`).
 *
 * « Nouveau code » a le focus, et il est là dans TOUS les états (préparation,
 * échec, refus, expiration) : la page change de mots, jamais de place.
 *
 * Deux sections de voisinage : `pairing:code` (le bandeau) et `pairing:ways`.
 */
export const CodeStep = memo(function CodeStep({ code, origin, language, onNewCode, onManualSetup, onChangeLanguage }: {
  code: CodeState;
  origin: CodeOrigin;
  language: PairingLanguage;
  onNewCode?: () => void;
  onManualSetup?: () => void;
  onChangeLanguage?: (language: PairingLanguage) => void;
}) {
  const { t } = useTranslation("pairing");
  const skin = useSkin();
  const words = wordsOf(code);
  const other: PairingLanguage = language === "fr" ? "en" : "fr";
  const digits = code.status === "active" || code.status === "expired" ? code.code : null;
  const typed = digits !== null && isPairingCode(digits);
  return (
    <JoinColumn>
      <Rise index={0}>
        {words.kicker ? <Text style={[styles.kicker, { color: skin.key }]}>{t(words.kicker)}</Text> : null}
        <DisplayTitle max={124} width={JOIN_WIDTH} lines={2} style={styles.title}>{t(words.title)}</DisplayTitle>
      </Rise>
      <Rise index={1} style={styles.gestures}>
        <Gesture rank={1} title={t("tvScanCamera")} hint={t("tvScanCameraHint")} />
        <Gesture rank={2} title={t("tvScanAim")} hint={t("tvScanAimHint")} />
        {/* Quatre signes : l'app mobile d'aujourd'hui les demande encore. */}
        <Gesture rank={3} title={t("tvScanAllow")} hint={t(typed ? "tvScanAllowTyped" : "tvScanAllowHint")} />
      </Rise>
      <Rise index={2}>
        <FocusSection focusKey={PAIRING_CODE_SECTION} style={[styles.band, { backgroundColor: skin.fill }]}>
          <View style={styles.way}>
            <Text style={[styles.wayHint, { color: skin.ink3 }]}>{t("tvScanWithout")}</Text>
            <Path places={[t("tvScanMe"), t("tvScanDevices"), t(typed ? "pairYourTV" : "quick.name")]} />
          </View>
          <CodeDigits code={digits} pending={code.status === "loading"} faded={code.status === "expired"} />
          <RoundButton icon="refresh" label={t("directNewCode")} focusKey={PAIRING_NEW_CODE_KEY} onPress={code.status === "loading" ? undefined : onNewCode} />
        </FocusSection>
      </Rise>
      <Rise index={3}>
        <FocusSection focusKey={PAIRING_WAYS_SECTION} style={styles.ways}>
          <Chip icon="key" label={t("tvUsePassword")} focusKey={PAIRING_MANUAL_KEY} onPress={onManualSetup} />
          <Chip icon="translate" label={OWN_NAME[other]} focusKey={PAIRING_LANGUAGE_KEY} onPress={onChangeLanguage ? () => onChangeLanguage(other) : undefined} />
        </FocusSection>
      </Rise>
      <Rise index={4} style={styles.origin}>
        <Icon name={origin.kind === "near" ? "server" : "globe"} size={27.6} color={skin.ink3} />
        <Text style={[styles.originText, { color: skin.ink3 }]} numberOfLines={1}>{originText(origin, t)}</Text>
      </Rise>
    </JoinColumn>
  );
});

/** Chaque langue, écrite dans la sienne. */
const OWN_NAME: Record<PairingLanguage, string> = { fr: "Français", en: "English" };

function wordsOf(code: CodeState): { kicker?: string; title: string } {
  if (code.status === "error") return { kicker: "tvCodeFailed", title: "tvCodeFailedTitle" };
  if (code.status === "expired") return { kicker: "tvCodeExpired", title: "tvCodeExpiredTitle" };
  if (code.status === "active" && code.refused) return { kicker: "tvRefused", title: "tvRefusedTitle" };
  return { title: "tvScanTitle" };
}

function originText(origin: CodeOrigin, t: (key: string, values?: Record<string, string>) => string): string {
  if (origin.kind === "relay") return t("tvCodeByRelay");
  return t(origin.kind === "near" ? "tvServerNear" : "tvServerAway", { name: origin.name });
}

function Gesture({ rank, title, hint }: { rank: number; title: string; hint: string }) {
  const skin = useSkin();
  return (
    <View style={styles.gesture}>
      <View style={[styles.rank, { backgroundColor: skin.fill2 }]}>
        <Text style={[styles.rankText, { color: skin.ink }]}>{rank}</Text>
      </View>
      <View style={styles.gestureTexts}>
        <Text style={[styles.gestureTitle, { color: skin.ink }]} numberOfLines={1}>{title}</Text>
        <Text style={[styles.gestureHint, { color: skin.ink3 }]} numberOfLines={1}>{hint}</Text>
      </View>
    </View>
  );
}

function Path({ places }: { places: string[] }) {
  const skin = useSkin();
  return (
    <View style={styles.path}>
      {places.map((place, index) => (
        <View key={place} style={styles.place}>
          {index > 0 ? <Icon name="chevronRight" size={21.6} color={alpha(skin.ink, 0.6)} /> : null}
          <Text style={[styles.placeText, { color: skin.ink }]} numberOfLines={1}>{place}</Text>
        </View>
      ))}
    </View>
  );
}

const styles = StyleSheet.create({
  kicker: raised({ ...fonts.bold, fontSize: 30, lineHeight: 42.6, marginBottom: 10 }),
  title: { marginTop: -1, marginBottom: 1 },
  gestures: { marginTop: 39, marginBottom: 1, gap: 22 },
  gesture: { flexDirection: "row", alignItems: "center", gap: 26, height: 85 },
  rank: { width: 70, height: 70, borderRadius: 35, borderCurve: "circular", alignItems: "center", justifyContent: "center" },
  rankText: { ...fonts.displayText, fontSize: 38, lineHeight: 46 },
  gestureTexts: { flex: 1, height: 85 },
  gestureTitle: raised({ ...fonts.bold, fontSize: 34, lineHeight: 42.5 }),
  gestureHint: { ...fonts.medium, fontSize: 26, lineHeight: 32.5, marginTop: 5.8 },
  band: { flexDirection: "row", alignItems: "center", gap: 26, marginTop: 44, marginBottom: 30, height: 124, paddingLeft: 32, paddingRight: 26, borderRadius: 32, borderCurve: "circular" },
  way: { flex: 1 },
  wayHint: raised({ ...fonts.medium, fontSize: 23, lineHeight: 32.66 }),
  path: { flexDirection: "row", alignItems: "center", gap: 10, marginTop: 3, marginBottom: 1 },
  place: { flexDirection: "row", alignItems: "center", gap: 10 },
  placeText: { ...fonts.bold, fontSize: 26, lineHeight: 36.92 },
  ways: { flexDirection: "row", alignItems: "center", gap: 16 },
  origin: { flexDirection: "row", alignItems: "center", gap: 12, marginTop: 29 },
  originText: { ...fonts.medium, fontSize: 23, lineHeight: 32.66, flexShrink: 1 },
});
