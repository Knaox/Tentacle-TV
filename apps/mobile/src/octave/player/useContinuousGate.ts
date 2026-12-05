/**
 * Octave (mobile) — la porte de la LECTURE CONTINUE (M-17) : le réglage de l'appareil (« Lecture continue », allumé
 * par défaut), la capacité `music.suggestions` du serveur et le réseau (jamais en mode hors ligne). Le lecteur la
 * suit (`followQueueWithSuggestions`, api-client) ; la rubrique « Suggestions pour la suite » d'une playlist (S1205)
 * lit la même condition (`useContinuousOn`).
 */

import { useEffect, useState } from "react";
import { createContinuousGate, useServerCapability, type ContinuousGate } from "@tentacle-tv/api-client";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { octaveContinuous } from "../settings/octaveSettings";

/** Réglage allumé, capacité déclarée, en ligne : tout doit dire oui. */
export function useContinuousOn(): boolean {
  const capable = useServerCapability("music.suggestions");
  const on = octaveContinuous.use();
  const offline = useOfflineMode();
  return capable && on && !offline;
}

export function useContinuousGate(): ContinuousGate {
  const [gate] = useState(createContinuousGate);
  const open = useContinuousOn();
  useEffect(() => gate.set(open), [gate, open]);
  return gate;
}
