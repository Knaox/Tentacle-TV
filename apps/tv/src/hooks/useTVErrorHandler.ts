import { useCallback, useRef } from "react";
import { useTranslation } from "react-i18next";
import { playbackErrorsSuppressed } from "@tentacle-tv/api-client";
import { isAudioTransientError, MPV_SOFTWARE_DECODE } from "@tentacle-tv/tv-core";
import { useAudioErrorRetry } from "./useAudioErrorRetry";
import { useTVDirectStreamRecovery } from "./useTVDirectStreamRecovery";
import { isFormatError, usePlaybackRecovery, type RecoverySources } from "./usePlaybackRecovery";
import { plog } from "../utils/playerDiag";

/**
 * Gestion d'erreur du lecteur : une erreur de CODEC en direct play bascule en
 * transcode forcé (en reprenant à la position courante, via captureReloadTicks)
 * plutôt que de surfacer l'erreur ; un 401/403 de stream en DIRECT STREAMING
 * redemande un token frais et recharge (useTVDirectStreamRecovery) ; un master
 * PrismCore refusé par AVPlayer se rejoue en forme muxée (onMasterRejected) ;
 * toute autre erreur (ou un codec déjà en transcode) est surfacée.
 *
 * AVANT tout cela, une erreur survenue après le démarrage est confiée à la
 * reprise (`usePlaybackRecovery`, montée ici) : un serveur coupé n'est pas un
 * refus de format — elle attend son retour et relance le flux sous la même
 * forme, au lieu de la forme muxée puis du transcodage forcé. Et, à
 * l'ouverture comme en lecture, un segment abandonné par AVPlayer sur un
 * transcodage qui tarde recharge la MÊME session (`useTranscodeReload`) : ni
 * échec, ni session neuve.
 *
 * Et avant encore, à l'ouverture comme en lecture, une sortie AUDIO
 * passagèrement indisponible (`useAudioErrorRetry`) : rejouée à la même forme
 * après un délai, jamais descendue ; dite si elle ne revient pas, et Lecture
 * relance alors le flux.
 */
export function useTVErrorHandler(args: {
  forceTranscode: boolean;
  captureReloadTicks: () => void;
  setVideoError: (e: string | null) => void;
  setForceTranscode: (on: boolean) => void;
  /** Récupération 401 direct-streaming : reconstruit l'URL avec un token frais.
   *  Absent (tvOS/local) → aucune récupération, comportement historique. */
  bumpReloadNonce?: () => void;
  setIsLoading?: (v: boolean) => void;
  /** tvOS/PrismCore : AVPlayer a refusé le master (`PRISM_MASTER_REJECTED`). */
  onMasterRejected?: () => void;
  /** Android TV Lite : mpv ne décode pas le repli en matériel → ExoPlayer le lit (`MPV_SOFTWARE_DECODE`). */
  handToExo?: () => void;
  /** Ce que la reprise lit du lecteur (état média et pipeline de flux). */
  recovery?: RecoverySources;
}) {
  const { forceTranscode, captureReloadTicks, setVideoError, setForceTranscode, bumpReloadNonce, setIsLoading, onMasterRejected } = args;
  const { t } = useTranslation("player");
  const { onSourceLost, onSlowSegment } = usePlaybackRecovery(args.recovery);
  const recoveryRef = useRef(args.recovery);
  recoveryRef.current = args.recovery;
  const onAudioError = useAudioErrorRetry(args.recovery, {
    setVideoError, setIsLoading, lostMessage: t("audioOutputLostPlay"),
  });
  const { tryDirectAuthRecovery } = useTVDirectStreamRecovery({
    captureReloadTicks, bumpReloadNonce, setVideoError, setIsLoading,
  });

  const handleError = useCallback((error: string) => {
    // Jellyfin en panne (dit par le serveur) : toute erreur est la panne — la
    // reprise l'attend et relance au retour (ni réessai audio, ni message).
    if (playbackErrorsSuppressed() && onSourceLost(error)) return;
    if (isAudioTransientError(error)) { onAudioError(error); return; }
    if (onSlowSegment(error)) return;
    if (onSourceLost(error)) return;
    if (error === MPV_SOFTWARE_DECODE && args.handToExo) {
      plog("err", "mpv sans décodeur matériel → ExoPlayer lit le repli");
      captureReloadTicks();
      setVideoError(null);
      args.handToExo();
      return;
    }
    if (error === "PRISM_MASTER_REJECTED") {
      plog("err", "master PrismCore refusé par AVPlayer → forme muxée");
      if (onMasterRejected) { onMasterRejected(); return; }
      // Sans rejeu possible : transcode serveur à la position courante.
      captureReloadTicks();
      setForceTranscode(true);
      return;
    }
    // 401/403 sur le stream en DIRECT streaming : token Jellyfin mort →
    // redemande d'un token frais + reload en direct (jamais de bascule proxy).
    if (tryDirectAuthRecovery(error)) { plog("err", "401/403 direct → refresh token + reload"); return; }
    if (isFormatError(error) && !forceTranscode) {
      // Bascule transcode en cours de lecture : reprendre à la position
      // courante (avant : repartait à zéro).
      plog("err", `erreur codec → bascule transcode forcé (${error})`);
      captureReloadTicks();
      setVideoError(null);
      setForceTranscode(true);
      return;
    }
    plog("err", `erreur SURFACÉE à l'écran : ${error}`);
    // Avant la première image, rien ne viendra plus : l'ouverture a échoué. Le
    // bandeau s'efface seul, et l'écran d'ouverture tournait ensuite pour toujours.
    // L'échec AVANT l'erreur : hors d'un évènement natif, chaque écriture rend
    // l'écran, et l'erreur seule y montrerait l'habillage (tv-core `playerOpened`).
    const state = recoveryRef.current?.s;
    if (state && !state.hasStarted) state.setOpenFailed(true);
    setVideoError(error);
  }, [forceTranscode, captureReloadTicks, tryDirectAuthRecovery, onMasterRejected, onSourceLost, onSlowSegment, onAudioError]); // eslint-disable-line react-hooks/exhaustive-deps

  return { handleError };
}
