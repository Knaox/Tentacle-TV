/**
 * Octave (web) — la porte de la LECTURE CONTINUE (M-17) : le réglage de l'appareil (« Lecture continue », allumé par
 * défaut), la capacité `music.suggestions` du serveur et le réseau du navigateur (`navigator.onLine`, ses évènements
 * `online` / `offline`). Pas le sondeur de connectivité de l'app : il tirerait tout le démarrage dans le lecteur, et
 * une panne du serveur se voit déjà (la demande échoue, la file s'arrête comme avant). Le lecteur la suit
 * (`followQueueWithSuggestions`, api-client).
 */

import { useEffect, useState, useSyncExternalStore } from "react";
import { createContinuousGate, useServerCapability, type ContinuousGate } from "@tentacle-tv/api-client";
import { useContinuousPlay } from "../settings/continuousPlayStore";

function subscribeOnline(listener: () => void): () => void {
  window.addEventListener("online", listener);
  window.addEventListener("offline", listener);
  return () => {
    window.removeEventListener("online", listener);
    window.removeEventListener("offline", listener);
  };
}

const readOnline = (): boolean => (typeof navigator === "undefined" ? true : navigator.onLine !== false);

export function useContinuousGate(): ContinuousGate {
  const [gate] = useState(createContinuousGate);
  const capable = useServerCapability("music.suggestions");
  const on = useContinuousPlay();
  const online = useSyncExternalStore(subscribeOnline, readOnline, () => true);
  useEffect(() => gate.set(capable && on && online), [capable, gate, on, online]);
  return gate;
}
