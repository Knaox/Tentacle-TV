/**
 * Octave (mobile) — la porte de la LECTURE CONTINUE (M-17) : le réglage de l'appareil (« Lecture continue », allumé
 * par défaut), la capacité `music.suggestions` du serveur et le réseau (jamais en mode hors ligne). Le lecteur la
 * suit (`followQueueWithSuggestions`, api-client).
 */

import { useEffect, useState } from "react";
import { createContinuousGate, useServerCapability, type ContinuousGate } from "@tentacle-tv/api-client";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { octaveContinuous } from "../settings/octaveSettings";

export function useContinuousGate(): ContinuousGate {
  const [gate] = useState(createContinuousGate);
  const capable = useServerCapability("music.suggestions");
  const on = octaveContinuous.use();
  const offline = useOfflineMode();
  useEffect(() => gate.set(capable && on && !offline), [capable, gate, offline, on]);
  return gate;
}
