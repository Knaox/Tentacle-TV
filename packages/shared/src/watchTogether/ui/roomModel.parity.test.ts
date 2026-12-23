/**
 * Parité de ce que montrent les écrans de la séance avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/ui_model.rs`) : l'ordre des
 * membres et leur état en mots, qui peut exclure, le voile d'attente, l'avis
 * « groupe sur un autre appareil ».
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { WtMemberDto, WtRoomStateDto } from "../../types/watchTogetherMessages";
import { roomMemberRows, waitingNotice } from "./roomModel";
import { elsewhereLabel } from "./elsewhereLabel";

const member = (userId: string, extra: Partial<WtMemberDto> = {}): WtMemberDto => ({
  userId, username: `nom-${userId}`, hasAvatar: false, online: true, inPlayback: true, buffering: false,
  playbackError: false, isHost: false, joinedAt: 10, ...extra,
});

const room = (extra: Partial<WtRoomStateDto>): WtRoomStateDto => ({
  groupId: "g", hostUserId: "h", epoch: 1, itemId: "film", paused: true, positionTicks: 0, stateAtServerTime: 0,
  pauseReason: null, waitingForUserIds: [], members: [member("h", { isHost: true, joinedAt: 5 }), member("moi", { joinedAt: 20 }),
    member("b", { joinedAt: 15, buffering: true }), member("c", { joinedAt: 15, playbackError: true }), member("d", { online: false, joinedAt: 1 })],
  ...extra,
});

const ROOMS: ParityInput<{ room: WtRoomStateDto; selfId: string | null }>[] = [];
for (const selfId of ["moi", "h", null]) {
  for (const [label, extra] of [
    ["sans attente", {}],
    ["en lecture", { paused: false, waitingForUserIds: ["b"] }],
    ["un membre charge", { waitingForUserIds: ["b"], waitCause: "buffering" }],
    ["un membre arrive", { waitingForUserIds: ["b"], arrivingUserIds: ["b"] }],
    ["deux membres", { waitingForUserIds: ["b", "c", "moi"] }],
    ["une barrière", { waitingForUserIds: ["b"], waitCause: "seek" }],
    ["deux, barrière", { waitingForUserIds: ["b", "c"], waitCause: "skip" }],
    ["un inconnu", { waitingForUserIds: ["zz"] }],
    ["seulement moi", { waitingForUserIds: ["moi"] }],
  ] as const) {
    ROOMS.push({ name: `${label}, vu de ${String(selfId)}`, input: { room: room(extra as Partial<WtRoomStateDto>), selfId } });
  }
}

// L'avis tel que le serveur l'envoie (la règle n'en lit que l'hôte) ; `hostUserId` manque chez un serveur d'avant.
type ElsewhereInput = { elsewhere: Parameters<typeof elsewhereLabel>[0] & Record<string, unknown>; selfId: string | null };
const ELSEWHERE: ParityInput<ElsewhereInput>[] = [
  { name: "le mien", input: { elsewhere: { groupId: "g", hostUsername: "Moi", hostUserId: "moi", itemId: null, memberCount: 2, deviceCount: 1 }, selfId: "moi" } },
  { name: "d'un autre", input: { elsewhere: { groupId: "g", hostUsername: "Alice", hostUserId: "a", itemId: "x", memberCount: 2, deviceCount: 1 }, selfId: "moi" } },
  { name: "sans nom", input: { elsewhere: { groupId: "g", hostUsername: "", itemId: null, memberCount: 1, deviceCount: 1 }, selfId: "moi" } },
  { name: "sans soi", input: { elsewhere: { groupId: "g", hostUsername: "Alice", hostUserId: "a", itemId: null, memberCount: 1, deviceCount: 1 }, selfId: null } },
];

describe("écrans de la séance — parité", () => {
  parityCases("watch_together/room_model.cases.json", ROOMS, ({ room: r, selfId }) => ({
    rows: roomMemberRows(r, selfId),
    waiting: waitingNotice(r, selfId),
  }));
  parityCases("watch_together/elsewhere_label.cases.json", ELSEWHERE, ({ elsewhere, selfId }) => elsewhereLabel(elsewhere, selfId));
});
