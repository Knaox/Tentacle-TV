import { useEffect, useState } from "react";
import { bootIntroGate, bootSound, useBootIntroReport } from "@tentacle-tv/brand-intro-native";
import { BOOT_INTRO_MAX_HOLD_MS, bootIntroOutcome, type BootIntroOutcome } from "@tentacle-tv/tv-core/boot";
import { OPENING } from "../../redesign/screens/overlays/openingTiming";

/** La traîne du son sur la première page ; le lecteur se libère ensuite. */
const SOUND_TAIL_MS = 5_000;

/**
 * Le premier écran, quel qu'il soit, est-il prêt (`bootIntroOutcome`, 8 s
 * d'attente au plus) ? Dans les deux sens : un écran prêt qui en ouvre un autre,
 * lui en chargement, se fait attendre. Commun aux deux ouvertures, native et
 * dessinée.
 */
export function useFirstScreen(): BootIntroOutcome {
  const [heldOut, setHeldOut] = useState(false);
  useEffect(() => {
    const timer = setTimeout(() => setHeldOut(true), OPENING.posedAt + BOOT_INTRO_MAX_HOLD_MS);
    return () => clearTimeout(timer);
  }, []);
  const report = useBootIntroReport();
  return bootIntroOutcome({
    route: report.route,
    screen: report.route === null ? null : report.screens[report.route] ?? null,
    blocked: report.blocked,
    pending: report.pending,
    heldMs: heldOut ? BOOT_INTRO_MAX_HOLD_MS : 0,
  });
}

/** Tant qu'elle se joue, rien ne sonne ni ne s'ouvre par-dessus ; partie, le son finit sa traîne. */
export function useOpeningLanded(landed: boolean): void {
  useEffect(() => {
    bootIntroGate.reportPlaying(!landed);
  }, [landed]);
  useEffect(() => {
    if (!landed) return undefined;
    const timer = setTimeout(() => bootSound.dispose(), SOUND_TAIL_MS);
    return () => clearTimeout(timer);
  }, [landed]);
}
