/**
 * Parité de l'état de salle (réducteur, effets d'un `wt:state`, arrivées et
 * départs de la lecture) avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/room_state.rs`) — cas communs
 * `core/parity/watch_together/{room_effects,room_reducer}.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { WtInviteDto, WtMemberDto, WtRoomStateDto, WtStateCause } from "../types/watchTogether";
import { isStaleRoomState, wtContinuesSession, wtReducer, wtStateEffects, type WtAction, type WtState } from "./roomState";

const T = 1_794_000_000_000;
const member = (userId: string, over: Partial<WtMemberDto> = {}): WtMemberDto => ({
  userId, username: `nom-${userId}`, hasAvatar: false, online: true, inPlayback: true, buffering: false,
  playbackError: false, isHost: userId === "u1", joinedAt: T - 60_000, ...over,
});
const room = (over: Partial<WtRoomStateDto> = {}): WtRoomStateDto => ({
  groupId: "g1", hostUserId: "u1", epoch: 12, itemId: "item-a", paused: false, positionTicks: 2_760_000_000,
  stateAtServerTime: T, pauseReason: null, waitingForUserIds: [], members: [member("u1"), member("u2")], ...over,
});
const next = (over: Partial<WtRoomStateDto> = {}) => room({ epoch: 13, ...over });

interface EffectsInput { prev: WtRoomStateDto | null; next: WtRoomStateDto; cause: WtStateCause; originUserId: string | null; selfId: string }
const e = (name: string, prev: WtRoomStateDto | null, state: WtRoomStateDto, cause: WtStateCause, originUserId: string | null, selfId = "u1"): ParityInput<EffectsInput> =>
  ({ name, input: { prev, next: state, cause, originUserId, selfId } });

const three = [member("u1"), member("u2"), member("u3")];
const EFFECTS: ParityInput<EffectsInput>[] = [
  e("premier état reçu", null, room(), "join", "u1"),
  e("état périmé (même epoch)", room(), room(), "presence", null),
  e("état périmé (epoch plus ancien)", room(), room({ epoch: 4 }), "pause", "u2"),
  e("même epoch dans une autre salle : frais", room(), room({ groupId: "g2" }), "join", "u1"),
  e("un membre entre", room(), next({ members: three }), "join", "u3"),
  e("j'entre dans une salle que je voyais déjà", room(), next({ members: three }), "join", "u1"),
  e("un membre part", room({ members: three }), next(), "leave", "u3"),
  e("un membre est expulsé", room({ members: three }), next(), "kick", "u1", "u2"),
  e("c'est moi qui pars (autre appareil)", room({ members: three }), next({ members: [member("u2"), member("u3")] }), "leave", "u1"),
  e("l'hôte change : c'est moi", room(), next({ hostUserId: "u2" }), "hostChange", null, "u2"),
  e("l'hôte change : un autre", room({ members: three }), next({ hostUserId: "u3", members: three }), "hostChange", null),
  e("l'hôte change vers un inconnu", room(), next({ hostUserId: "fantome" }), "hostChange", null),
  e("un membre ne peut pas lire", room(), next({ members: [member("u1"), member("u2", { playbackError: true, inPlayback: false })] }), "presence", "u2"),
  e("je ne peux pas lire", room(), next({ members: [member("u1", { playbackError: true, inPlayback: false }), member("u2")] }), "presence", "u1"),
  e("il ne pouvait déjà pas lire", room({ members: [member("u1"), member("u2", { playbackError: true })] }), next({ members: [member("u1"), member("u2", { playbackError: true })] }), "presence", null),
  e("pause par un autre", room(), next({ paused: true, pauseReason: "user" }), "pause", "u2"),
  e("pause par moi", room(), next({ paused: true, pauseReason: "user" }), "pause", "u1"),
  e("pause par un autre appareil sans origine", room(), next({ paused: true, pauseReason: "user" }), "pause", null),
  e("reprise par un autre", room({ paused: true, pauseReason: "user" }), next(), "play", "u2"),
  e("seek par un autre", room(), next({ positionTicks: 9_000_000_000 }), "seek", "u2"),
  e("seek par un membre parti depuis", room({ members: three }), next({ positionTicks: 1 }), "seek", "u3"),
  e("saut exécuté par le serveur", room(), next({ positionTicks: 900_000_000 }), "skip", null),
  e("premier lancement d'un titre", room({ itemId: null }), next({ itemId: "item-b" }), "setItem", "u2"),
  e("lancement par moi", room({ itemId: null }), next({ itemId: "item-b" }), "setItem", "u1"),
  e("épisode suivant", room(), next({ itemId: "item-b" }), "setItem", "u2"),
  e("lancement sans état d'avant", null, room({ itemId: "item-b" }), "setItem", "u2"),
  e("setItem sans titre", room(), next({ itemId: null }), "setItem", "u2"),
  e("un membre rejoint la lecture", room({ members: [member("u1"), member("u2", { inPlayback: false })] }), next({ members: [member("u1"), member("u2", { inPlayback: false })], arrivingUserIds: ["u2"] }), "presence", "u2"),
  e("« Rejoindre ici » : il regardait déjà", room(), next({ arrivingUserIds: ["u2"] }), "presence", "u2"),
  e("il arrivait et n'arrivera pas", room({ members: [member("u1"), member("u2", { inPlayback: false })], arrivingUserIds: ["u2"] }), next({ members: [member("u1"), member("u2", { inPlayback: false })] }), "presence", null),
  e("il arrivait : il est là", room({ arrivingUserIds: ["u2"], members: [member("u1"), member("u2", { inPlayback: false })] }), next(), "presence", "u2"),
  e("il arrivait : il échoue", room({ arrivingUserIds: ["u2"], members: [member("u1"), member("u2", { inPlayback: false })] }), next({ members: [member("u1"), member("u2", { inPlayback: false, playbackError: true })] }), "presence", "u2"),
  e("un membre quitte la lecture", room(), next({ members: [member("u1"), member("u2", { inPlayback: false })] }), "presence", "u2"),
  e("tout le monde recharge au changement de titre", room(), next({ itemId: "item-b", members: [member("u1", { inPlayback: false }), member("u2", { inPlayback: false })] }), "setItem", "u2"),
  e("il quitte la lecture mais arrive encore", room({ arrivingUserIds: ["u2"] }), next({ arrivingUserIds: ["u2"], members: [member("u1"), member("u2", { inPlayback: false })] }), "presence", "u2"),
  e("mon autre appareil quitte la lecture", room(), next({ members: [member("u1", { inPlayback: false }), member("u2")] }), "presence", "u1"),
  e("reprise planifiée, sans origine", room({ paused: true, pauseReason: "buffering" }), next({ stateAtServerTime: T + 400 }), "schedule", null),
  e("d'une salle à une autre", room(), room({ groupId: "g2", epoch: 1, hostUserId: "u9", members: [member("u1"), member("u9")] }), "join", "u1"),
  e("séance où je n'étais pas", room({ members: [member("u2"), member("u3")] }), next({ members: three }), "join", "u9"),
];

describe("effets d'un état de salle — parité", () => {
  parityCases("watch_together/room_effects.cases.json", EFFECTS, ({ prev, next: state, cause, originUserId, selfId }) => ({
    stale: isStaleRoomState(prev, state),
    continues: wtContinuesSession(prev, state, cause, originUserId, selfId),
    effects: wtStateEffects(prev, state, cause, originUserId, selfId),
  }));
});

const invite = (inviteId: string): WtInviteDto =>
  ({ inviteId, groupId: "g1", fromUserId: "u2", fromUsername: "nom-u2", itemId: inviteId === "i2" ? "item-a" : null, itemName: inviteId === "i2" ? "Un film" : null });
const empty: WtState = { room: null, invites: [] };
const REDUCER: ParityInput<{ state: WtState; actions: WtAction[] }>[] = [
  { name: "aucune action", input: { state: empty, actions: [] } },
  { name: "une salle posée", input: { state: empty, actions: [{ type: "set_room", room: room() }] } },
  { name: "une salle retirée", input: { state: { room: room(), invites: [invite("i1")] }, actions: [{ type: "set_room", room: null }] } },
  { name: "un état frais remplace", input: { state: { room: room(), invites: [] }, actions: [{ type: "room_state", state: next({ paused: true, pauseReason: "user" }) }] } },
  { name: "un état périmé est jeté", input: { state: { room: next(), invites: [] }, actions: [{ type: "room_state", state: room({ paused: true }) }] } },
  { name: "un état d'une autre salle remplace", input: { state: { room: next(), invites: [] }, actions: [{ type: "room_state", state: room({ groupId: "g2", epoch: 1 }) }] } },
  { name: "un état sans salle d'avant", input: { state: empty, actions: [{ type: "room_state", state: room() }] } },
  { name: "invitations posées, ajoutée, en double, retirée", input: { state: empty, actions: [
    { type: "set_invites", invites: [invite("i1")] }, { type: "add_invite", invite: invite("i2") },
    { type: "add_invite", invite: invite("i1") }, { type: "remove_invite", inviteId: "i1" }, { type: "remove_invite", inviteId: "absente" },
  ] } },
  { name: "réseau réordonné : 14, 13, 15", input: { state: { room: room(), invites: [] }, actions: [
    { type: "room_state", state: room({ epoch: 14, positionTicks: 14 }) }, { type: "room_state", state: room({ epoch: 13, positionTicks: 13 }) },
    { type: "room_state", state: room({ epoch: 15, positionTicks: 15 }) },
  ] } },
];

describe("réducteur de la séance — parité", () => {
  parityCases("watch_together/room_reducer.cases.json", REDUCER, ({ state, actions }) => actions.reduce(wtReducer, state));
});
