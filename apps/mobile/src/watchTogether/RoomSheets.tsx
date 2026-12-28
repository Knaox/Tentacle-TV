import { useEffect } from "react";
import { usePathname } from "expo-router";
import { isHomePath } from "@tentacle-tv/shared";
import { SkinProvider } from "@/kit";
import { useStartupOverlaysQuiet } from "@/startup/useStartupOverlay";
import { ChatSheet } from "./chat/ChatSheet";
import { InboxSheet } from "./invite/InboxSheet";
import { InviteSheet } from "./invite/InviteSheet";
import { askRoom } from "./session/roomDoor";
import { setRoomSheet, useRoomSheet } from "./session/roomSheets";
import { useRoomSession } from "./session/roomStore";

/**
 * Inviter, répondre à une invitation, écrire au groupe : les feuilles que tout écran peut ouvrir. La boîte des invitations s'ouvre d'elle-même à
 * l'accueil, le démarrage fini, une fois par invitation sur cet appareil (le moteur retient lesquelles).
 */
export function RoomSheets() {
  const sheet = useRoomSheet();
  const session = useRoomSession();
  const quiet = useStartupOverlaysQuiet();
  const home = isHomePath(usePathname());
  const invites = session?.invites ?? [];
  const waiting = invites.map((invite) => invite.inviteId).join(" ");

  useEffect(() => {
    if (!quiet || !home || !waiting) return;
    let gone = false;
    void askRoom({ type: "inboxClaim", inviteIds: waiting.split(" ") }).then((reply) => {
      if (!gone && reply.ok && reply.data.length > 0) setRoomSheet("inbox");
    });
    return () => { gone = true; };
  }, [quiet, home, waiting]);

  // Plus de groupe, plus d'invitation : la feuille n'a plus d'objet.
  const inGroup = session?.isInGroup === true;
  useEffect(() => {
    if (((sheet === "invite" || sheet === "chat") && !inGroup) || (sheet === "inbox" && !waiting)) setRoomSheet(null);
  }, [sheet, inGroup, waiting]);

  return (
    <SkinProvider>
      <InviteSheet visible={sheet === "invite"} onClose={close} />
      <ChatSheet visible={sheet === "chat"} compose onClose={close} />
      <InboxSheet visible={sheet === "inbox"} invites={invites} onClose={close} />
    </SkinProvider>
  );
}

const close = () => setRoomSheet(null);
