import { useEffect, useRef, type ReactNode } from "react";
import { usePathname } from "expo-router";
import { askCore, useCoreFeature, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import { useConnectivity } from "@/offline/useConnectivity";
import { guardPlayer } from "@/player/openPlayer";
import { RoomSheets } from "./RoomSheets";
import { AwayRoom } from "./away/AwayRoom";
import { writeDraft } from "./chat/draftStore";
import { askAffinity, askRoom } from "./session/roomDoor";
import { listenToRoom } from "./session/roomEvents";
import { holdForTheRoom } from "./session/roomGate";
import { isWatching, setPath } from "./session/roomPaths";
import { forgetRoom, showRoom, useRoomSession } from "./session/roomStore";

/**
 * REGARDER ENSEMBLE, monté une fois à la racine. Le moteur tient la soirée ; ici, on lui dit de l'ouvrir, on suit ce qu'il en
 * dit (`roomEvents`), et on pose les feuilles qui peuvent paraître partout.
 *
 * Elle existe là où l'adhésion est par appareil (serveur 1.31.1) et en connexion directe (SyncPlay). Face à un serveur d'avant,
 * le téléphone et le bureau d'un même compte se marcheraient dessus : rien ne s'ouvre, rien ne se montre.
 */
export function WatchTogetherProvider({ children }: { children: ReactNode }) {
  const byDevice = useCoreFeature("watchTogether.joinHere");
  const syncPlay = useCoreFeature("watchTogether.syncplay");
  const here = useCoreFeature("watchTogether.session") && (byDevice || syncPlay);
  const pathname = usePathname();
  setPath(pathname);

  // Un autre compte, un autre serveur : le moteur rouvre la soirée de lui-même, tant qu'elle est ouverte.
  const opened = useRef(false);
  useEffect(() => {
    if (here === opened.current) return;
    opened.current = here;
    if (!here) {
      forgetRoom();
      void askRoom({ type: "sessionClose" });
      return;
    }
    void (async () => {
      await listenToRoom();
      const reply = await askRoom({ type: "sessionOpen" });
      if (!reply.ok || !opened.current) return;
      showRoom({ session: reply.data });
      const chat = await askRoom({ type: "chatView" });
      if (chat.ok) showRoom({ chat: chat.data });
      await askAffinity({ type: "view" });
    })();
  }, [here]);

  useEffect(() => guardPlayer(holdForTheRoom), []);

  // Un match ne s'ouvre pas par-dessus un film : l'affinité sait si cet appareil regarde.
  const session = useRoomSession();
  const inRoom = session?.isInGroup === true;
  const watching = isWatching();
  useEffect(() => { if (inRoom) void askAffinity({ type: "watching", watching }); }, [inRoom, watching]);

  // Un message commencé pour une salle ne part jamais dans une autre.
  const roomId = session?.room?.groupId ?? null;
  useEffect(() => () => writeDraft(""), [roomId]);

  // Le réseau revient : le canal n'attend pas son recul, qui a pu monter à trente secondes.
  const online = useConnectivity().state === "online";
  useEffect(() => {
    if (online && opened.current) void whenCoreDoorSettled().then((door) => door && askCore(door, { domain: "library", type: "channelRetry" }));
  }, [online]);

  return (
    <>
      {children}
      {here ? <AwayRoom /> : null}
      {here ? <RoomSheets /> : null}
    </>
  );
}
