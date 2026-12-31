import { useEffect } from "react";
import { voiceQueryStep } from "@tentacle-tv/tv-core";
import { navigationRef } from "../navigation/navigationRef";
import { railNavigate } from "../navigation/railNavigate";
import { listenVoiceSource } from "../platform/voiceSource";
import { dropVoiceQuery, offerVoiceQuery, peekVoiceQuery, subscribeVoiceQuery } from "./voiceQuery";

/**
 * Chercher à la voix depuis n'importe quel écran : ce que la télécommande
 * demande (`platform/voiceSource`) ouvre la recherche, qui la prend. Où elle
 * mène est décidé par tv-core (`voiceQueryStep`) : une demande qui ne peut pas
 * encore aboutir (démarrage, « Qui regarde ? », code PIN) attend le prochain
 * changement d'écran, puis s'oublie.
 */
function settle(): void {
  const query = peekVoiceQuery();
  if (!query) return;
  const route = navigationRef.isReady() ? (navigationRef.getCurrentRoute()?.name ?? null) : null;
  // L'ordre d'écouter vaut une phrase : seule une phrase VIDE se jette.
  const step = voiceQueryStep({ query: query.text ?? "…", ageMs: Date.now() - query.at, route });
  if (step === "openSearch") railNavigate("Search");
  else if (step === "drop") dropVoiceQuery();
}

export function VoiceSearchHost() {
  useEffect(() => {
    const stops = [subscribeVoiceQuery(settle), navigationRef.addListener("state", settle), listenVoiceSource(offerVoiceQuery)];
    return () => {
      for (const stop of stops) stop();
    };
  }, []);
  return null;
}
