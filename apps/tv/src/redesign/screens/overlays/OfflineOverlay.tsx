import { memo, useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { OFFLINE_VEIL, confirmBlur, confirmPress } from "@tentacle-tv/tv-core";
import { connectivityCopy, type ConnectivityCase } from "@tentacle-tv/shared";
import { PillButton } from "../../controls/PillButton";
import { useRemoteHints } from "../../remote/remoteHints";
import { STATE_BARE_INSET, StatePage } from "../../state/StatePage";
import { BlockingPage } from "./BlockingPage";
import { NoticeToast } from "./NoticeToast";

/**
 * Le serveur ne répond plus : tout l'écran est couvert, et rien ne se
 * referme tant que la connexion n'est pas revenue. La mascotte pleure, deux
 * phrases disent lequel des trois cas partagés se présente (`cause` :
 * pas de réseau, serveur Tentacle hors ligne, Jellyfin injoignable — shared
 * `connectivityCase.ts`), et deux gestes : réessayer, ou déjumeler l'appareil —
 * la sortie quand le serveur est hors service pour de bon.
 *
 * « Déjumeler cet appareil » se fait à DOUBLE appui, comme « Déconnexion »
 * dans les réglages : le premier arme (« Confirmer le déjumelage », et un avis
 * au pied dit ce qui va se passer), le second exécute, quitter le bouton
 * désarme — la règle de tv-core (`panels/confirmPress`). L'état armé est un
 * état d'AFFICHAGE, local à la vue ; `initialArmed` le pose à l'ouverture
 * (banc).
 *
 * Posé sur l'écran courant, qu'il couvre en entier (`BlockingPage`). Contrat :
 * monté par l'app quand `useServerReachable` tombe ; `onRetry` relance le test
 * (`retrying` pendant qu'il court), `onUnpair` efface tout ce qui lie la TV au
 * compte, sans attendre le réseau, et revient au jumelage. Le focus reste DANS
 * le panneau et Retour quitte l'application : c'est l'intégration qui le tient.
 *
 * Clés de focus : `offline:retry`, `offline:unpair` ; groupe
 * `offline:panel` (le panneau, où l'intégration retient le focus).
 */

export interface OfflineOverlayProps {
  /** Lequel des trois cas — le serveur par défaut. */
  cause?: ConnectivityCase;
  /** Sans serveur Tentacle : le serveur qui ne répond pas est Jellyfin. */
  jellyfinAlone?: boolean;
  retrying?: boolean;
  initialArmed?: boolean;
  onRetry?: () => void;
  onUnpair?: () => void;
}

/** La seule action à double appui du voile. */
const UNPAIR = "unpair";

/** Le cas le plus fréquent se dit avec les mots d'une TV : elle attend, et tout revient seul. */
const wordsOf = (cause: ConnectivityCase, jellyfinAlone: boolean) =>
  cause === "server"
    ? { titleKey: jellyfinAlone ? "errors:connectivityJellyfinTitle" : "errors:tvServerDownTitle", hintKey: "errors:tvServerDownHint" }
    : connectivityCopy(cause);

export const OfflineOverlay = memo(function OfflineOverlay({ cause = "server", jellyfinAlone = false, retrying = false, initialArmed = false, onRetry, onUnpair }: OfflineOverlayProps) {
  const { t } = useTranslation(["common", "pairing", "errors"]);
  const copy = wordsOf(cause, jellyfinAlone);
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
      <StatePage title={t(copy.titleKey)} note={t(copy.hintKey)} crying inset={STATE_BARE_INSET}>
        <PillButton variant="primary" icon="refresh" label={retrying ? t("retrying") : t("retry")} focusKey={OFFLINE_VEIL.retry} onPress={retrying ? undefined : onRetry} />
        <PillButton label={t(armed ? "pairing:tvUnpairConfirm" : "pairing:tvUnpairDevice")} focusKey={OFFLINE_VEIL.unpair} onPress={pressUnpair} onFocusChange={leaveUnpair} />
      </StatePage>
      {/* Seul, sans calque autour : une vue plein écran posée sur les boutons, même vide, les cachait à tvOS, et DROITE
          ne menait plus à « Déjumeler cet appareil ». */}
      <NoticeToast notice={armed ? { id: 1, title: t(hints.unpairAgain) } : null} />
    </BlockingPage>
  );
});
