/**
 * Octave (mobile) — la file d'envoi des ordres est au MOTEUR (`octave.orderSend`, la même qu'au bureau) : il la garde sur le
 * téléphone et la rejoue, fusionnée, à chaque retour du réseau. Ici, à l'ouverture d'Octave, seulement lui dire d'envoyer ce
 * qu'une app fermée trop tôt y avait laissé ; il relit alors aussi les pages des playlists gardées.
 */
import { useEffect } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";

export function useOctaveOrderSync(): void {
  useEffect(() => {
    void whenCoreDoorSettled().then((door) => door && askCore(door, { domain: "octave", type: "orderFlush" }));
  }, []);
}
