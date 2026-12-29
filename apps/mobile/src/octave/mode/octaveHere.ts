/**
 * Octave (mobile) — OCTAVE EST-IL LÀ pour ce compte ? Le moteur le tient (`octave.modeNow`) et dit chaque changement
 * (`octave.modeChanged`) : ce que le serveur déclare, le droit du compte, le hors ligne, une panne qui n'est jamais une absence.
 * Avant sa première réponse, la photographie du dernier lancement (`tentacle_octave_launch`), lue du stockage préchargé : ni
 * trou à la place du commutateur, ni page blanche. Une seule lecture pour la porte d'Octave, l'en-tête des films et les réglages.
 */
import { useEffect, useSyncExternalStore } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { OctaveModeNow } from "@tentacle-tv/core/generated/octave/OctaveModeNow";
import { whenCoreLaunched } from "@/core/coreLaunch";
import { readLaunchMirror } from "../launch/octaveLaunchRules";
import { octaveStorage } from "./octaveModeStore";
import { currentOctaveOwner } from "./octaveOwner";

const ABSENT: OctaveModeNow = { verdict: "leave", switchShown: false, available: false };
const UNKNOWN: OctaveModeNow = { verdict: "wait", switchShown: false, available: false };
const REMEMBERED: OctaveModeNow = { verdict: "open", switchShown: true, available: true };

let told: OctaveModeNow | null = null;
let following = false;
const watchers = new Set<() => void>();

function show(next: OctaveModeNow): void {
  told = next;
  watchers.forEach((tell) => tell());
}

/** Ce que la dernière fois avait établi, pour CE compte. */
function photograph(): OctaveModeNow {
  const owner = currentOctaveOwner();
  const mirror = readLaunchMirror(octaveStorage()?.getItem("tentacle_octave_launch"));
  return owner !== null && mirror?.owner === owner && mirror.available ? REMEMBERED : UNKNOWN;
}

async function ask(entered: boolean): Promise<void> {
  await whenCoreLaunched();
  const door = await whenCoreDoorSettled();
  // Sans moteur, aucune page d'Octave n'a de quoi répondre : les films, eux, s'ouvrent.
  if (!door) return show(ABSENT);
  if (!following) {
    following = true;
    door.subscribe((event) => {
      if (event.domain === "octave" && event.type === "modeChanged") show(event.view);
    });
  }
  const answer = await askCore(door, { domain: "octave", type: "modeNow", entered });
  if (answer.ok) show(answer.data);
}

let asked = false;
function subscribe(tell: () => void): () => void {
  watchers.add(tell);
  if (!asked) {
    asked = true;
    void ask(false);
  }
  return () => {
    watchers.delete(tell);
  };
}

const read = (): OctaveModeNow => told ?? photograph();

export const useOctaveHere = (): OctaveModeNow => useSyncExternalStore(subscribe, read, read);

/** Une page d'Octave est ouverte : la photographie du prochain lancement se tient à jour à partir de là. */
export function useOctaveEntered(): void {
  useEffect(() => {
    asked = true;
    void ask(true);
  }, []);
}
