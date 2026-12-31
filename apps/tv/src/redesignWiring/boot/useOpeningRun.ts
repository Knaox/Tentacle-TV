import { useCallback, useEffect, useRef, useState } from "react";
import { runOnJS, useFrameCallback, useSharedValue, type SharedValue } from "react-native-reanimated";
import { bootSound } from "@tentacle-tv/brand-intro-native";
import {
  BOOT_SOUND_FILE_AT,
  INTRO_HOLD_AT,
  INTRO_SOUND_TA_OFFSET_S,
  TA_DUM_GAP_S,
  bootSoundLeads,
} from "@tentacle-tv/tv-core/boot";
import { OPENING } from "../../redesign/screens/overlays/openingTiming";
import { useFirstScreen, useOpeningLanded } from "./useFirstScreen";

/** Où tombe le « dum » dans le fichier du son : la vague, le « ta », puis lui. */
const DUM_AT = (INTRO_SOUND_TA_OFFSET_S + TA_DUM_GAP_S) * 1000;

/**
 * Une image qui traîne (le fil d'interface pris par le montage de l'app) est
 * absorbée au lieu d'être sautée : la mascotte marque une pause, jamais un saut.
 * Le son demandé, l'horloge suit le temps réel : le fondu reste calé sur lui.
 */
const MAX_FRAME_MS = 34;
const UNSET = -1;

export interface OpeningRun {
  scene: SharedValue<number>;
  leave: SharedValue<number>;
  waiting: boolean;
  landed: boolean;
}

/**
 * Le DÉROULÉ de l'ouverture : la mascotte arrive d'elle-même ; dès que tout est
 * posé ET que le premier écran, quel qu'il soit, est prêt (`bootIntroOutcome`, la
 * règle du film : 8 s d'attente au plus), le fondu part. Le ta-dum se cale sur
 * lui : « dum », et la page paraît, là où l'écran du poulpe s'allumait. Demandé
 * d'avance, il ne retarde rien si la page est prête tôt ; la page prête après,
 * elle paraît avec lui, une demi-seconde plus tard. Son coupé, ou pas encore
 * préparé : aussitôt, en silence.
 */
export function useOpeningRun(soundWanted: Promise<boolean>): OpeningRun {
  const scene = useSharedValue(0);
  const leave = useSharedValue(0);
  const ready = useSharedValue(false);
  /** Ce que le « dum » demande d'avance (0 : pas de son). */
  const soundLead = useSharedValue(0);
  const leaveAt = useSharedValue(UNSET);
  const [landed, setLanded] = useState(false);
  const [waiting, setWaiting] = useState(false);

  const sound = useRef<Promise<boolean> | null>(null);
  if (sound.current === null) {
    sound.current = soundWanted
      .then((wanted) => (wanted ? bootSound.prepare() : null))
      .then((prepared) => {
        if (!prepared?.ready) return false;
        // De la décision au départ du fichier : la reprise du film après son attente (Android TV : l'avance de la sortie).
        soundLead.value = bootSoundLeads(prepared.outputLeadMs).releaseDelayMs + (BOOT_SOUND_FILE_AT - INTRO_HOLD_AT) + DUM_AT;
        return true;
      });
  }

  const land = useCallback(() => setLanded(true), []);
  const play = useCallback((at: number) => bootSound.playAt(at), []);
  const frame = useFrameCallback((info) => {
    "worklet";
    const elapsed = info.timeSincePreviousFrame ?? 0;
    const going = leaveAt.value !== UNSET;
    const now = scene.value + (going ? elapsed : Math.min(elapsed, MAX_FRAME_MS));
    scene.value = now;
    if (!going) {
      const lead = soundLead.value;
      if (!ready.value || now < OPENING.posedAt - lead) return;
      leaveAt.value = Math.max(OPENING.posedAt, now + lead);
      if (lead > 0) runOnJS(play)(info.timestamp + (leaveAt.value - now) - DUM_AT);
      return;
    }
    if (now < leaveAt.value) return;
    leave.value = Math.min(1, (now - leaveAt.value) / OPENING.leaveMs);
    if (leave.value === 1) runOnJS(land)();
  }, true);

  const outcome = useFirstScreen();
  useEffect(() => {
    ready.value = outcome === "go";
  }, [outcome, ready]);

  useEffect(() => {
    const slow = setTimeout(() => setWaiting(true), OPENING.waitingAt);
    return () => clearTimeout(slow);
  }, []);
  useOpeningLanded(landed);
  useEffect(() => {
    if (landed) frame.setActive(false);
  }, [landed, frame]);

  return { scene, leave, waiting: waiting && outcome === "wait", landed };
}
