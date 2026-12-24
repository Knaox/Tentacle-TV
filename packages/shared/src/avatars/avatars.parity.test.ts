/**
 * Parité des avatars (la troupe, l'invitation unique, son sujet) avec le cœur
 * Rust (`core/crates/tentacle-core/src/accounts/avatars/`) — cas communs
 * `core/parity/accounts/avatars.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { AVATAR_CHARACTERS, AVATAR_COLLECTIONS, avatarsOf, findAvatar, type AvatarCollection } from "./avatarCatalog";
import {
  AVATAR_INVITE_ROUND_KEY, AVATAR_INVITE_SEEN_KEY, MOBILE_AVATAR_INVITE_ROUND, honorAvatarInviteRound, parseInvitedSubjects,
  shouldInviteToAvatars, withSubjectInvited, withoutSubjectInvited, type AvatarInviteContext,
} from "./avatarInvite";
import { avatarInviteSubject, type AvatarInviteSubjectInput } from "./avatarInviteSubject";

type Op =
  | { op: "catalog" }
  | { op: "find"; id: string }
  | { op: "shouldInvite"; context: AvatarInviteContext }
  | { op: "parseInvited"; raw?: string | null }
  | { op: "invited"; invited: string[]; subjectId: string }
  | { op: "round"; storedRound: string | null; storedInvited: string | null; round: number }
  | { op: "subject"; input: AvatarInviteSubjectInput };

const INPUTS: ParityInput<Op>[] = [{ name: "la troupe, dans l'ordre de la galerie", input: { op: "catalog" } }];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

for (const id of ["huit", "somnambule", "Huit", "inconnu", ""]) add(`find — « ${id} »`, { op: "find", id });

const base: AvatarInviteContext = { eligible: true, subjectId: "lea", canChangePhoto: true, online: true, hasPhoto: false, busy: false, invited: [] };
add("invitation — tout y est", { op: "shouldInvite", context: base });
add("invitation — plateforme qui n'invite pas", { op: "shouldInvite", context: { ...base, eligible: false } });
add("invitation — pas de sujet", { op: "shouldInvite", context: { ...base, subjectId: null } });
add("invitation — photo qu'on ne peut pas changer", { op: "shouldInvite", context: { ...base, canChangePhoto: false } });
add("invitation — hors ligne", { op: "shouldInvite", context: { ...base, online: false } });
add("invitation — a déjà une photo", { op: "shouldInvite", context: { ...base, hasPhoto: true } });
add("invitation — Jellyfin n'a pas répondu", { op: "shouldInvite", context: { ...base, hasPhoto: undefined } });
add("invitation — occupé", { op: "shouldInvite", context: { ...base, busy: true } });
add("invitation — déjà invité", { op: "shouldInvite", context: { ...base, invited: ["tom", "lea"] } });
add("invitation — un autre a été invité", { op: "shouldInvite", context: { ...base, invited: ["tom"] } });

for (const raw of [undefined, null, "", "[]", '["lea","tom"]', '["lea",3,null,"tom"]', '{"lea":true}', '"lea"', "pas du json", "null"]) {
  add(`liste des invités — ${JSON.stringify(raw)}`, { op: "parseInvited", raw });
}
const many = Array.from({ length: 22 }, (_, index) => `sujet-${index}`);
for (const [invited, subjectId] of [[[], "lea"], [["tom", "lea", "zoe"], "lea"], [["tom"], "lea"], [many, "nouveau"], [many, "sujet-21"], [["lea", "lea"], "lea"]] as const) {
  add(`inviter ${subjectId} parmi ${invited.length}`, { op: "invited", invited: [...invited], subjectId });
}
for (const storedRound of [null, "", "1", "2", "3", "02", " 2", "2.9", "2x", "x", "-1", "+2", "0"]) {
  for (const storedInvited of [null, "[]", '["lea"]']) {
    for (const round of storedRound === "0" || storedRound === "x" || storedRound === "-1" ? [0, MOBILE_AVATAR_INVITE_ROUND] : [MOBILE_AVATAR_INVITE_ROUND]) {
      add(`tour ${round} — retenu ${JSON.stringify(storedRound)}, invités ${storedInvited}`, { op: "round", storedRound, storedInvited, round });
    }
  }
}

const LEA = "0f8fad5b-d9cb-469f-a165-70867728950e";
const SUBJECTS: AvatarInviteSubjectInput[] = [
  { accountId: "moi", accountHasPhoto: undefined, profile: null, listed: undefined, devicePhoto: false },
  { accountId: "moi", accountHasPhoto: true, profile: null, listed: [{ userId: "moi", imageTag: null }], devicePhoto: false },
  { accountId: null, accountHasPhoto: false, profile: null, listed: undefined, devicePhoto: true },
  { accountId: "moi", accountHasPhoto: true, profile: { id: LEA, imageTag: null }, listed: undefined, devicePhoto: true },
  { accountId: "moi", accountHasPhoto: true, profile: { id: LEA, imageTag: "abc" }, listed: undefined, devicePhoto: false },
  { accountId: "moi", accountHasPhoto: false, profile: { id: LEA, imageTag: null }, listed: [{ userId: LEA.toUpperCase().replace(/-/g, ""), imageTag: "posée ailleurs" }], devicePhoto: true },
  { accountId: "moi", accountHasPhoto: false, profile: { id: LEA, imageTag: "ancienne" }, listed: [{ userId: LEA, imageTag: null }], devicePhoto: true },
  { accountId: "moi", accountHasPhoto: false, profile: { id: LEA, imageTag: "gardée" }, listed: [{ userId: "autre", imageTag: null }], devicePhoto: true },
  { accountId: "moi", accountHasPhoto: false, profile: { id: LEA, imageTag: null }, listed: [], devicePhoto: false },
];
SUBJECTS.forEach((input, index) => add(`sujet de l'invitation — ${index}`, { op: "subject", input }));

function run(input: Op): unknown {
  switch (input.op) {
    case "catalog":
      return {
        collections: AVATAR_COLLECTIONS, characters: AVATAR_CHARACTERS,
        byCollection: (AVATAR_COLLECTIONS as readonly AvatarCollection[]).map((collection) => avatarsOf(collection).map((avatar) => avatar.id)),
        keys: { seen: AVATAR_INVITE_SEEN_KEY, round: AVATAR_INVITE_ROUND_KEY, mobileRound: MOBILE_AVATAR_INVITE_ROUND },
      };
    case "find": return findAvatar(input.id) ?? null;
    case "shouldInvite": return shouldInviteToAvatars(input.context);
    case "parseInvited": return parseInvitedSubjects(input.raw);
    case "invited": return { with: withSubjectInvited(input.invited, input.subjectId), without: withoutSubjectInvited(input.invited, input.subjectId) };
    case "round": {
      const kept = new Map<string, string>();
      if (input.storedRound !== null) kept.set(AVATAR_INVITE_ROUND_KEY, input.storedRound);
      if (input.storedInvited !== null) kept.set(AVATAR_INVITE_SEEN_KEY, input.storedInvited);
      const writes: [string, string][] = [];
      const forgot = honorAvatarInviteRound({ getItem: (key) => kept.get(key) ?? null, setItem: (key, value) => void writes.push([key, value]) }, input.round);
      return { forgot, writes };
    }
    case "subject": return avatarInviteSubject(input.input);
  }
}

describe("avatars — parité", () => {
  parityCases("accounts/avatars.cases.json", INPUTS, run);
});
