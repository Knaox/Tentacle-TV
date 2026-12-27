/**
 * UN SEUL CANAL vers le serveur. Le moteur en tient un (ajouts, santé de Jellyfin, musique) ; Watch Together, la Famille, les
 * droits et les réglages d'un autre appareil se lisent encore en TypeScript et en ouvraient un second : deux battements, et
 * deux séances pour un téléphone. Ils passent désormais par celui du moteur (`channelRelay`), sans que rien ne change pour eux.
 */
import { askCore, carrySocket, whenCoreDoorSettled, type SocketCarrier } from "@tentacle-tv/api-client";
import type { CoreDoor } from "@tentacle-tv/core";
import type { ServerChannelStatus } from "@tentacle-tv/core/generated/ServerChannelStatus";
import type { WsServerMessage } from "@tentacle-tv/shared";

export function carryEngineChannel(): void {
  /** Ce qui a été dit depuis la dernière demande : la réponse, partie avant, ne l'efface pas. */
  let told = 0;
  const ask = (send: (door: CoreDoor) => Promise<unknown>): void => {
    void whenCoreDoorSettled().then((door) => (door ? send(door) : undefined));
  };
  const carrier: SocketCarrier = {
    hold: (on) => ask(async (door) => {
      const before = told;
      const answer = await askCore(door, { domain: "library", type: "channelRelay", on });
      if (answer.ok && told === before) say(answer.data);
    }),
    send: (message) => ask((door) => askCore(door, { domain: "library", type: "channelSend", message: { ...message } })),
    retry: () => ask((door) => askCore(door, { domain: "library", type: "channelRetry" })),
  };
  const here = carrySocket(carrier);
  const say = (status: ServerChannelStatus): void => {
    told += 1;
    here.status(status);
  };
  void whenCoreDoorSettled().then((door) => {
    // Le moteur n'a pas démarré : la connexion se tient de nouveau ici, comme avant.
    if (!door) return void carrySocket(null);
    door.subscribe((event) => {
      if (event.domain !== "library") return;
      if (event.type === "channelStatus") say(event.status);
      else if (event.type === "channelMessage") here.message(event.message as unknown as WsServerMessage);
    });
  });
}
