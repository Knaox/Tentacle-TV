/**
 * Ce que veut dire un lien ou un texte remis à Octave par le système : le moteur le lit (`octave.arrival`). App fermée, le lien
 * est là avant lui ; on l'attend. Sans moteur, ou s'il ne répond pas : la bibliothèque.
 */
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { OctaveArrival } from "@tentacle-tv/core/generated/octave/OctaveArrival";
import type { OctaveArrivalAsk } from "@tentacle-tv/core/generated/octave/OctaveArrivalAsk";
import { whenCoreLaunched } from "@/core/coreLaunch";

export async function arrivalOf(ask: OctaveArrivalAsk): Promise<OctaveArrival> {
  await whenCoreLaunched();
  const door = await whenCoreDoorSettled();
  const answer = door && (await askCore(door, { domain: "octave", type: "arrival", ...ask }));
  return answer?.ok ? answer.data : { kind: "library" };
}
