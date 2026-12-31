import { useEffect, useRef, useState } from "react";
import { bootSound } from "@tentacle-tv/brand-intro-native";
import { BOOT_SOUND_MAX_OUTPUT_LEAD_MS, INTRO_SOUND_TA_OFFSET_S } from "@tentacle-tv/tv-core/boot";
import { OPENING } from "../../redesign/screens/overlays/openingTiming";
import { nativeOpening } from "./nativeOpening";
import { useFirstScreen, useOpeningLanded } from "./useFirstScreen";

/** Le « ta » dans le fichier du son. */
const TA_AT = INTRO_SOUND_TA_OFFSET_S * 1000;
/** Le temps que la demande joigne la file du son, tout en natif. */
const SCHEDULE_MS = 30;

/**
 * Le DÉROULÉ de l'ouverture native : elle est déjà partie quand React arrive ;
 * il reste à la faire partir, dès que le premier écran est prêt. « Ta », et la
 * page commence à paraître ; « dum », elle est là. Le son ne retarde rien sur
 * Apple TV ; sur Android TV il demande l'avance de la sortie, prise sur l'arrivée
 * de la mascotte quand la page est prête tôt. Coupé, ou pas encore préparé : la
 * même chose, en silence.
 */
export function useNativeOpeningRun(soundWanted: Promise<boolean>): boolean {
  const [landed, setLanded] = useState(false);
  const outcome = useFirstScreen();
  useOpeningLanded(landed);

  /** Le son préparé, et l'avance qu'il demande ; nul : en silence. */
  const sound = useRef<{ aheadMs: number } | null>(null);
  useEffect(() => {
    void soundWanted.then((wanted) => (wanted ? bootSound.prepare() : null)).then((prepared) => {
      if (prepared?.ready) sound.current = { aheadMs: prepared.outputLeadMs === null ? 0 : TA_AT + SCHEDULE_MS + Math.min(prepared.outputLeadMs, BOOT_SOUND_MAX_OUTPUT_LEAD_MS) };
    });
  }, [soundWanted]);

  useEffect(() => {
    if (outcome !== "go") return undefined;
    const leave = () => {
      const { current } = sound;
      void nativeOpening.leave({ fadeMs: OPENING.leaveMs, soundLeadMs: current ? TA_AT : -1, soundAheadMs: current?.aheadMs, imagesMs: OPENING.imagesMs }).then(() => setLanded(true));
    };
    // Un peu avant que tout soit posé : le natif tient l'heure exacte (son horloge repart quand l'app
    // paraît à l'écran, d'où la relecture). Et deux images au moins, le temps que la page prête, et sa
    // première rangée, soient montées dessous.
    let timer: ReturnType<typeof setTimeout> | undefined;
    let frame = 0;
    const ask = () => {
      const early = Math.max(OPENING.askBeforeMs, sound.current?.aheadMs ?? 0);
      const left = OPENING.posedAt - early - (nativeOpening.elapsed() ?? OPENING.posedAt);
      if (left > 0) timer = setTimeout(ask, left);
      else frame = requestAnimationFrame(() => { frame = requestAnimationFrame(leave); });
    };
    ask();
    return () => {
      clearTimeout(timer);
      cancelAnimationFrame(frame);
    };
  }, [outcome]);

  return landed;
}
