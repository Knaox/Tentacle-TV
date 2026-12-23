/**
 * Tient `jellyfinRoute.ts` au pas du CŒUR : la route à chaque relecture de la
 * session, puis chaque fois qu'elle change (`session/jellyfinRoute`) ; et les
 * signaux du client vers le cœur — une requête en direct sans réponse, un
 * réseau qui change.
 */
import type { CoreDoor, CoreEvent } from "@tentacle-tv/core";
import { askCore } from "./askCore";
import { noteJellyfinRoute, provideJellyfinRouteReporter } from "./jellyfinRoute";

let attached: CoreDoor | null = null;

/** La route telle que le cœur la tient maintenant. */
export async function refreshJellyfinRoute(door: CoreDoor): Promise<void> {
  const answer = await askCore(door, { domain: "session", type: "jellyfinRoute" });
  if (answer.ok) noteJellyfinRoute(answer.data);
}

/** Écoute la route du cœur et lui remet les signaux du client. Une fois par porte. */
export function attachJellyfinRoute(door: CoreDoor): void {
  if (attached === door) return;
  attached = door;
  door.subscribe((event: CoreEvent) => {
    if (event.domain === "session" && event.type === "jellyfinRoute") noteJellyfinRoute(event.route);
    if (event.domain === "session" && event.type === "changed" && !event.session) noteJellyfinRoute(null);
  });
  const signal = (type: "jellyfinRouteFailed" | "networkChanged") => {
    void askCore(door, { domain: "session", type }).then((answer) => {
      if (answer.ok) noteJellyfinRoute(answer.data);
    });
  };
  provideJellyfinRouteReporter({ failed: () => signal("jellyfinRouteFailed"), networkChanged: () => signal("networkChanged") });
  void refreshJellyfinRoute(door);
}
