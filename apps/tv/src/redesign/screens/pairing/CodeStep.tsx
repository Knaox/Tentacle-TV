import { memo, type ReactNode } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Chip } from "../../controls/Chip";
import { PillButton } from "../../controls/PillButton";
import { ProgressBar } from "../../controls/ProgressBar";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts, text } from "../../theme/tokens";
import { JOIN_WIDTH, JoinColumn } from "./JoinColumn";
import { LANGUAGES } from "./languages";
import type { CodeState, PairingLanguage } from "./pairingTypes";
import { serverHost, spacedCode } from "./readable";

/**
 * L'écran du code — celui du relais comme celui du serveur saisi à la main. À
 * gauche, ce qu'il faut faire, en trois gestes numérotés, le chemin sans
 * appareil photo et le code, puis les recours ; la mascotte, à droite, tient le
 * QR code (`PairingView`, `CodeSheet`).
 *
 * `qrLink` présent : on vise l'écran avec son téléphone. Absent : on tape le
 * code dans l'app, et les gestes le disent.
 *
 * Groupes de focus : `pairing:card` (Réessayer, Générer un nouveau code,
 * « Utiliser un mot de passe ») et `pairing:side` (« Changer de serveur »), côte
 * à côte au pied de la colonne.
 */

const SCAN_STEPS = [["tvScanCamera", "tvScanCameraHint"], ["tvScanAim", "tvScanAimHint"], ["tvScanAllow", "tvScanAllowHint"]] as const;
const TYPE_STEPS = ["tvStepOpenApp", "tvStepPairTv", "tvStepEnterCode"] as const;

export const CodeStep = memo(function CodeStep({ source, code, serverUrl, codeFirst = false, language, onRetry, onManualSetup, onChangeServer, onChangeLanguage }: {
  source: "relay" | "server";
  code: CodeState;
  serverUrl?: string;
  /** Le premier écran de l'app : ni accueil avant lui, ni croix ; la langue s'y choisit. */
  codeFirst?: boolean;
  language: PairingLanguage;
  onRetry?: () => void;
  onManualSetup?: () => void;
  onChangeServer?: () => void;
  onChangeLanguage?: (language: PairingLanguage) => void;
}) {
  const { t } = useTranslation(["pairing", "common"]);
  const skin = useSkin();
  const relay = source === "relay";
  const { status } = code;
  const link = code.status === "active" ? code.qrLink : undefined;
  const refused = code.status === "active" && code.refused === true;
  const title = refused ? "tvRefusedTitle" : status === "expired" ? "codeExpired" : link ? "tvScanTitle" : "tvPairTitle";

  const recourses: ReactNode[] = [];
  if (status === "error") recourses.push(<PillButton key="retry" variant="brand" icon="refresh" label={t("common:retry")} focusKey="pairing:retry" onPress={onRetry} />);
  if (status === "expired") recourses.push(<PillButton key="new" variant="brand" icon="refresh" label={t("pairing:generateNewCode")} focusKey="pairing:regenerate" onPress={onRetry} />);
  if (relay) recourses.push(<PillButton key="manual" icon="key" label={t("pairing:tvUsePassword")} focusKey="pairing:manual" onPress={onManualSetup} />);
  if (codeFirst) {
    for (const entry of LANGUAGES) {
      recourses.push(
        <Chip key={entry.code} label={entry.label} selected={entry.code === language} focusKey={`pairing:lang:${entry.code}`} onPress={onChangeLanguage ? () => onChangeLanguage(entry.code) : undefined} />,
      );
    }
  }

  return (
    <JoinColumn bare={codeFirst}>
      {refused ? <Text style={[styles.kicker, { color: skin.key }]}>{t("pairing:tvRefused")}</Text> : null}
      <DisplayTitle max={124} width={JOIN_WIDTH} lines={2}>{t(`pairing:${title}`)}</DisplayTitle>
      {status === "error" || status === "expired" ? (
        <Text style={[styles.error, { color: skin.ink2 }]}>{t(status === "error" ? "pairing:relayError" : "pairing:codeExpireNote")}</Text>
      ) : (
        <>
          <View style={styles.steps}>
            {link
              ? SCAN_STEPS.map(([gesture, hint], index) => <Gesture key={gesture} rank={index + 1} title={t(`pairing:${gesture}`)} hint={t(`pairing:${hint}`)} />)
              : TYPE_STEPS.map((gesture, index) => <Gesture key={gesture} rank={index + 1} title={t(`pairing:${gesture}`)} />)}
          </View>
          <CodeLine code={code} link={link} />
        </>
      )}
      <View style={styles.actions}>
        {recourses.length > 0 ? <FocusGroup focusKey="pairing:card" style={styles.group}>{recourses}</FocusGroup> : null}
        {relay ? null : (
          <FocusGroup focusKey="pairing:side" style={styles.group}>
            <PillButton icon="server" label={t("pairing:changeServer")} focusKey="pairing:changeServer" onPress={onChangeServer} />
          </FocusGroup>
        )}
      </View>
      {serverUrl ? (
        <View style={styles.server}>
          <Icon name="server" size={28} color={skin.ink3} />
          <Text style={[text.small, styles.shrink]} numberOfLines={1}>{serverHost(serverUrl)}</Text>
        </View>
      ) : null}
    </JoinColumn>
  );
});

function Gesture({ rank, title, hint }: { rank: number; title: string; hint?: string }) {
  const skin = useSkin();
  return (
    <View style={styles.gesture}>
      <View style={[styles.rank, { backgroundColor: skin.fill2 }]}>
        <Text style={[styles.rankText, { color: skin.ink }]}>{rank}</Text>
      </View>
      <View style={styles.shrink}>
        <Text style={[styles.gestureTitle, { color: skin.ink }]}>{title}</Text>
        {hint ? <Text style={[styles.gestureHint, { color: skin.ink3 }]}>{hint}</Text> : null}
      </View>
    </View>
  );
}

/** Le bandeau du code : le chemin sans appareil photo et le code en clair, et le temps qui reste. */
function CodeLine({ code, link }: { code: CodeState; link?: string }) {
  const { t } = useTranslation(["pairing", "quickConnect"]);
  const skin = useSkin();
  if (code.status !== "active") {
    return code.status === "loading" ? <Text style={[styles.wait, { color: skin.ink2 }]}>{t("pairing:tvPreparingCode")}</Text> : null;
  }
  const { remainingSeconds: remaining, totalSeconds: total } = code;
  const time = `${Math.floor(remaining / 60)}:${String(Math.max(0, remaining % 60)).padStart(2, "0")}`;
  // Quatre signes : le jumelage ; six ou huit : la connexion rapide.
  const path = [t("pairing:tvScanMe"), t("pairing:tvScanDevices"), code.code.length === 4 ? t("pairing:pairYourTV") : t("quickConnect:title")];
  return (
    <View style={[styles.band, { backgroundColor: skin.fill }]}>
      <View style={styles.shrink}>
        <Text style={[styles.bandHint, { color: skin.ink3 }]}>{t(link ? "pairing:tvScanWithout" : "pairing:tvScanInApp")}</Text>
        <View style={styles.path}>
          {path.map((place, index) => (
            <View key={place} style={styles.place}>
              {index > 0 ? <Icon name="chevronRight" size={20} color={skin.ink3} /> : null}
              <Text style={[styles.placeText, { color: skin.ink }]} numberOfLines={1}>{place}</Text>
            </View>
          ))}
        </View>
      </View>
      <View style={styles.codeBlock}>
        <Text style={[styles.code, code.code.length > 6 ? styles.longCode : null, { color: skin.ink }]} accessibilityLabel={code.code.split("").join(" ")}>{spacedCode(code.code)}</Text>
        <Text style={[styles.time, { color: skin.ink3 }]}>{t("pairing:expiresIn", { time })}</Text>
        <ProgressBar value={total > 0 ? remaining / total : 0} />
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  kicker: { ...fonts.bold, fontSize: 30, lineHeight: 40, marginBottom: 12 },
  steps: { marginTop: 40, gap: 20 },
  gesture: { flexDirection: "row", alignItems: "center", gap: 26 },
  rank: { width: 70, height: 70, borderRadius: 35, alignItems: "center", justifyContent: "center" },
  rankText: { ...fonts.displayMid, fontSize: 38, lineHeight: 46 },
  gestureTitle: { ...fonts.bold, fontSize: 33, lineHeight: 42 },
  gestureHint: { ...fonts.medium, fontSize: 26, lineHeight: 36 },
  shrink: { flexShrink: 1 },
  error: { ...fonts.medium, fontSize: 31, lineHeight: 44, marginTop: 28, maxWidth: 760 },
  wait: { ...fonts.semibold, fontSize: 28, lineHeight: 38, marginTop: 40, height: 122 },
  band: { flexDirection: "row", alignItems: "center", justifyContent: "space-between", gap: 26, marginTop: 38, height: 124, paddingLeft: 32, paddingRight: 30, borderRadius: 32 },
  bandHint: { ...fonts.medium, fontSize: 23, lineHeight: 32 },
  path: { flexDirection: "row", alignItems: "center", marginTop: 4 },
  place: { flexDirection: "row", alignItems: "center", gap: 10 },
  placeText: { ...fonts.bold, fontSize: 26, lineHeight: 36, marginRight: 10 },
  codeBlock: { alignItems: "stretch" },
  code: { ...fonts.displayMid, fontSize: 60, lineHeight: 62, letterSpacing: 3, textAlign: "right", fontVariant: ["tabular-nums"] },
  longCode: { fontSize: 50, lineHeight: 58 },
  time: { ...fonts.medium, fontSize: 20, lineHeight: 26, textAlign: "right", marginBottom: 6, fontVariant: ["tabular-nums"] },
  actions: { flexDirection: "row", gap: 16, marginTop: 36 },
  group: { flexDirection: "row", alignItems: "center", gap: 26 },
  server: { flexDirection: "row", alignItems: "center", gap: 12, marginTop: 26 },
});
