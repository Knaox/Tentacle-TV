import type { JellyfinUser } from "../../middleware/auth";
import { isItemVisibleTo } from "../itemAccess/itemVisibility";
import { allowChat } from "./chatRate";
import { sendToMember } from "./memberDevices";
import type { Room, RoomMember } from "./roomTypes";
import { wtSrvLog } from "./wtServerLog";

/**
 * Watch Together — le TITRE QUI ATTEND dans une salle (`wt:program`, capacité
 * `watchTogether.program`).
 *
 * Seul dans son groupe, on choisit un titre sans le lancer : le client le dit
 * au serveur, qui le garde pour qui rejoindra et pour les invitations. Il ne
 * touche ni à l'état de lecture ni à son `epoch` : rien ne démarre, et un
 * client d'avant ne voit aucune différence.
 *
 * Il ne voyage PAS dans l'état de la salle, le même pour tous : chaque membre
 * reçoit le sien, selon ce que Jellyfin l'autorise à voir. Qui n'a pas droit au
 * titre sait seulement qu'un titre attend — ni identifiant, ni nom.
 */

/** Dit à ce membre le titre qui attend ; rien si la salle en a changé entre-temps. */
async function tell(room: Room, member: RoomMember): Promise<void> {
  const { program, programSerial } = room;
  const visible = program !== null && await isItemVisibleTo(member.userId, program);
  if (room.programSerial !== programSerial || room.program !== program) return;
  if (room.members.get(member.userId) !== member) return;
  sendToMember(member, { type: "wt:program", itemId: visible ? program : null, waits: program !== null });
}

/** Un membre met ce titre au programme (`null` : plus rien n'attend). */
export async function handleProgram(room: Room, user: Pick<JellyfinUser, "userId" | "username">, itemId: string | null): Promise<void> {
  if (!allowChat(room, user.userId, "program")) return;
  // On ne propose que ce qu'on a le droit de voir.
  if (itemId !== null && !(await isItemVisibleTo(user.userId, itemId))) return;
  if (!room.members.has(user.userId)) return;
  room.program = itemId;
  room.programSerial += 1;
  wtSrvLog(`${user.username} → titre au programme`, { waits: itemId !== null });
  await Promise.all([...room.members.values()].map((member) => tell(room, member)));
}

/** À l'entrée d'un membre, et quand il redemande l'état : le titre qui attend, s'il y en a un. */
export async function sendProgram(userId: string, room: Room): Promise<void> {
  const member = room.members.get(userId);
  if (member && room.program !== null) await tell(room, member);
}
