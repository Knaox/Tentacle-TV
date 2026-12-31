import { useEffect, useRef, useState } from "react";
import { bootSound } from "@tentacle-tv/brand-intro-native";
import { INTRO_SOUND_TA_OFFSET_S } from "@tentacle-tv/tv-core/boot";
import { OPENING } from "../../redesign/screens/overlays/openingTiming";
import { nativeOpening } from "./nativeOpening";
import { useFirstScreen, useOpeningLanded } from "./useFirstScreen";

/**
 * Le DÉROULÉ de l'ouverture native : elle est déjà partie quand React arrive ;
 * il reste à la faire partir, dès que le premier écran est prêt. « Ta », et la
 * page commence à paraître ; « dum », elle est là. Le son ne retarde donc rien.
 * Coupé, ou pas encore préparé : la même chose, en silence.
 */
export function useNativeOpeningRun(soundWanted: Promise<boolean>): boolean {
  const [landed, setLanded] = useState(false);
  const outcome = useFirstScreen();
  useOpeningLanded(landed);

  const soundReady = useRef(false);
  useEffect(() => {
    void soundWanted.then((wanted) => (wanted ? bootSound.prepare() : null)).then((prepared) => {
      soundReady.current = prepared?.ready === true;
    });
  }, [soundWanted]);

  useEffect(() => {
    if (outcome !== "go") return undefined;
    const leave = () => {
      const soundLeadMs = soundReady.current ? INTRO_SOUND_TA_OFFSET_S * 1000 : -1;
      void nativeOpening.leave({ fadeMs: OPENING.leaveMs, soundLeadMs, imagesMs: OPENING.imagesMs }).then(() => setLanded(true));
    };
    // Un peu avant que tout soit posé : le natif tient l'heure exacte. Et deux images au moins,
    // le temps que la page prête, et sa première rangée, soient montées dessous.
    const early = OPENING.posedAt - OPENING.askBeforeMs - (nativeOpening.elapsed() ?? OPENING.posedAt);
    let frame = 0;
    const timer = setTimeout(() => {
      frame = requestAnimationFrame(() => {
        frame = requestAnimationFrame(leave);
      });
    }, Math.max(0, early));
    return () => {
      clearTimeout(timer);
      cancelAnimationFrame(frame);
    };
  }, [outcome]);

  return landed;
}
