import { useEffect, useImperativeHandle, useRef } from "react";
import { TentacleCast, type CastStatusEvent } from "../../../modules/tentacle-cast";
import type { SurfaceProps } from "./surface";

/** La télé a rendu son dernier mot sur ce titre : l'écran ne lui demande plus rien. */
const PHASE = { finished: "ended", error: "failed" } as const;

/**
 * Une TÉLÉ (Google Cast, Android) est un lecteur comme un autre : elle reçoit l'ouverture du moteur, l'app raconte ce qu'elle
 * fait. Rien à dessiner ici : l'image est chez elle, le téléphone montre ses commandes par-dessus.
 */
export function CastSurface({ ref, load, teller, paused, onPausedByItself, onProgress }: SurfaceProps) {
  const number = load.load;
  const seen = useRef({ load: 0, started: false, paused });
  seen.current.paused = paused;

  useImperativeHandle(ref, () => ({
    seek: (seconds) => {
      teller.tell(number, { seeking: true });
      TentacleCast.seek(seconds);
    },
    // Une autre piste refait son flux : le moteur en ouvre un.
    audio: () => undefined,
    subtitle: () => undefined,
    tune: () => undefined,
    checkStream: () => teller.notice(number, { kind: "streamChecked", ended: null, untilSeconds: null }),
    release: () => TentacleCast.endSession(),
    enterPictureInPicture: () => undefined,
  }), [number, teller]);

  useEffect(() => {
    seen.current = { load: number, started: false, paused: seen.current.paused };
    const beside = load.subtitle.kind === "file" ? load.subtitle.key : null;
    const text = load.files.find((file) => file.key === beside);
    const opening = TentacleCast.load({
      url: load.url,
      contentType: load.contentType ?? "video/mp4",
      title: load.title,
      subtitle: load.subtitleLine ?? undefined,
      imageUrl: load.posterUrl ?? undefined,
      startSeconds: load.startSeconds,
      durationSeconds: Math.max(0, (load.durationSeconds ?? 0) - load.offsetSeconds),
      // Une salle qui attend, un film mis en pause : la télé s'ouvre dessus sans le lancer.
      autoplay: !seen.current.paused,
      textTrackUrl: text?.url,
      textTrackLanguage: text?.language ?? undefined,
      textTrackName: text?.label,
    });
    void opening.then((taken) => { if (!taken) teller.failed(number, { kind: "engineFailed" }); });

    const heard = (status: CastStatusEvent) => {
      // Ce que la télé dit encore du titre d'avant.
      if (status.contentId !== null && status.contentId !== load.url) return;
      const { playerState, idleReason, position, duration } = status;
      if (playerState === "idle") {
        if (idleReason === "finished") teller.tell(number, { phase: PHASE.finished }, { kind: "ended" });
        else if (idleReason === "error") teller.failed(number, { kind: "engineFailed" });
        return;
      }
      const plays = playerState === "playing" || playerState === "paused";
      const first = plays && !seen.current.started;
      seen.current.started ||= plays;
      onProgress(position, 0);
      const landed = plays && teller.current().seeking;
      teller.tell(number, {
        phase: "ready", started: seen.current.started, buffering: !plays, seeking: false, positionSeconds: position,
        durationSeconds: duration > 0 ? duration : null,
      }, ...(first ? [{ kind: "firstFrame" as const }] : landed ? [{ kind: "seekLanded" as const, seconds: position }] : []));
      const still = playerState === "paused";
      if (!plays || still === seen.current.paused) return;
      // Son premier mot : le geste fait pendant qu'elle chargeait l'emporte. Ensuite, c'est sa télécommande : l'écran suit.
      if (!first) onPausedByItself(still);
      else if (still) TentacleCast.play();
      else TentacleCast.pause();
    };
    const listening = TentacleCast.addListener("onCastStatus", heard);
    return () => listening?.remove();
  }, [number]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    if (!seen.current.started) return;
    if (paused) TentacleCast.pause();
    else TentacleCast.play();
  }, [paused]);

  return null;
}
