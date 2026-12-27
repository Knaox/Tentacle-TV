/** Ce que l'écran de l'ouverture demande au moteur, branché. */
import { octaveLaunch } from "@/octave/launch/octaveLaunch";
import { octaveSkipLaunchPin } from "@/octave/settings/octaveSettings";
import { askFamily } from "../askFamily";
import { askWhoGate, renewWhoGate, type GateAsks } from "./whoGate";

const ASKS: GateAsks = {
  opening: async (quiet) => {
    const answer = await askFamily({ domain: "family", type: "whoOpening", wait: true, quiet });
    return answer.ok ? answer.data : null;
  },
  fresh: async () => {
    const answer = await askFamily({ domain: "family", type: "whoFresh" });
    return answer.ok ? answer.data : null;
  },
};

/** Rouvert dans Octave, « Ne pas demander le code PIN au démarrage » allumé : l'identité gardée, sans l'écran d'office. */
const quietly = (): boolean => octaveLaunch().inOctave && octaveSkipLaunchPin.get();

export const askGate = (): Promise<void> => askWhoGate(ASKS, quietly());

/** La liste montrée, relue. Faux : le serveur ne répond pas. */
export async function reloadGate(): Promise<boolean> {
  const answer = await askFamily({ domain: "family", type: "whoBoardAtLaunch" });
  if (answer.ok) renewWhoGate(answer.data);
  return answer.ok;
}
