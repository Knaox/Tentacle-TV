import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useTranslation } from "react-i18next";
import { OFFLINE_VEIL, confirmBlur, confirmPress } from "@tentacle-tv/tv-core";
import { connectivityCopy, type ConnectivityCase } from "@tentacle-tv/shared";
import { PillButton } from "../../controls/PillButton";
import { Icon } from "../../icons/Icon";
import { useRemoteHints } from "../../remote/remoteHints";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";
import { colors, fonts } from "../../theme/tokens";
import { ConfirmPill } from "../settings/ConfirmPill";
import { BlockingPage } from "./BlockingPage";

/**
 * Le serveur ne répond plus : tout l'écran est couvert, et rien ne se
 * referme tant que la connexion n'est pas revenue. La pieuvre pleure, deux
 * phrases disent lequel des trois cas partagés se présente (`cause` :
 * pas de réseau, serveur Tentacle hors ligne, Jellyfin injoignable — shared
 * `connectivityCase.ts`) et quoi vérifier, et deux gestes : réessayer, ou
 * déjumeler l'appareil — la sortie quand le serveur est hors service pour de bon.
 *
 * « Déjumeler cet appareil » se fait à DOUBLE appui, comme « Déconnexion »
 * dans les réglages : le premier arme (« Confirmer le déjumelage », et une
 * ligne dit ce qui va se passer), le second exécute, quitter le bouton
 * désarme — la règle de tv-core (`panels/confirmPress`). L'état armé est un
 * état d'AFFICHAGE, local à la vue ; `initialArmed` le pose à l'ouverture
 * (banc).
 *
 * Posé sur l'écran courant (l'accueil, le plus souvent), qu'il couvre en
 * entier (`BlockingPage`). Contrat : monté par l'app quand `useServerReachable` tombe ;
 * `onRetry` relance le test (`retrying` pendant qu'il court), `onUnpair`
 * efface tout ce qui lie la TV au compte, sans attendre le réseau, et revient
 * au jumelage. Le focus reste DANS le panneau et Retour quitte l'application :
 * c'est l'intégration qui le tient.
 *
 * Clés de focus : `offline:retry`, `offline:unpair` ; groupe
 * `offline:panel` (le panneau, où l'intégration retient le focus).
 */

export interface OfflineOverlayProps {
  /** Le serveur injoignable, en petit : ce qu'on dira à l'administrateur. */
  serverUrl?: string;
  /** Lequel des trois cas — le serveur par défaut. */
  cause?: ConnectivityCase;
  retrying?: boolean;
  initialArmed?: boolean;
  onRetry?: () => void;
  onUnpair?: () => void;
}

/** La seule action à double appui du voile. */
const UNPAIR = "unpair";

export const OfflineOverlay = memo(function OfflineOverlay({
  serverUrl,
  cause = "server",
  retrying = false,
  initialArmed = false,
  onRetry,
  onUnpair,
}: OfflineOverlayProps) {
  const { t } = useTranslation(["common", "pairing", "errors"]);
  const copy = connectivityCopy(cause);
  const hints = useRemoteHints();
  const [armedAction, setArmedAction] = useState<typeof UNPAIR | null>(initialArmed ? UNPAIR : null);
  const armed = armedAction !== null;

  const pressUnpair = useCallback(() => {
    const step = confirmPress(armedAction, UNPAIR);
    setArmedAction(step.armed);
    if (step.run) onUnpair?.();
  }, [armedAction, onUnpair]);

  const leaveUnpair = useCallback((focused: boolean) => {
    if (!focused) setArmedAction((current) => confirmBlur(current, UNPAIR));
  }, []);

  return (
    <BlockingPage focusKey={OFFLINE_VEIL.group}>
      <StatePage
        title={t(copy.titleKey)}
        note={t(copy.hintKey)}
        crying
        inset={STATE_BARE_INSET}
        footer={
          <>
            {/* Toujours là, invisible au repos : armer ne décale rien. */}
            <View style={[styles.line, { opacity: armed ? 1 : 0 }]}>
              <Icon name="alert" size={30} color={colors.accent} />
              <Text style={styles.armedText} numberOfLines={1}>{t(hints.unpairAgain)}</Text>
            </View>
            {serverUrl ? (
              <View style={[styles.line, styles.server]}>
                <Icon name="wifiOff" size={28} color={colors.textTertiary} />
                <Text style={styles.serverText} numberOfLines={1}>{serverUrl}</Text>
              </View>
            ) : null}
          </>
        }
      >
        <PillButton
          variant="primary"
          icon="refresh"
          label={retrying ? t("retrying") : t("retryConnection")}
          focusKey={OFFLINE_VEIL.retry}
          onPress={retrying ? undefined : onRetry}
        />
        <ConfirmPill
          label={t("pairing:tvUnpairDevice")}
          icon="logout"
          tone="danger"
          armed={armed}
          armedLabel={t("pairing:tvUnpairConfirm")}
          focusKey={OFFLINE_VEIL.unpair}
          onPress={pressUnpair}
          onFocusChange={leaveUnpair}
        />
      </StatePage>
    </BlockingPage>
  );
});

const styles = StyleSheet.create({
  line: { flexDirection: "row", alignItems: "center", gap: 14 },
  armedText: { ...fonts.semibold, fontSize: 26, lineHeight: 36, color: colors.accent },
  server: { marginTop: 22 },
  serverText: { ...fonts.medium, fontSize: 24, color: colors.textTertiary },
});
