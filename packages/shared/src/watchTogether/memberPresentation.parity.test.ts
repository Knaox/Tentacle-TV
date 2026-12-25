/**
 * Parité de ce qu'on dit d'un membre, de qui écrit et de l'accès d'un compte
 * avec le cœur Rust (`core/crates/tentacle-core/src/watch_together/presentation.rs`)
 * — cas communs `core/parity/watch_together/presentation.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { wtAccessFromSyncPlay, wtMayCreate, wtMayJoin, type WtMemberDto } from "../types/watchTogether";
import { wtMemberStatus, wtMemberStatusLabelKey } from "./memberPresentation";
import { typingLabelKey } from "./typingLabel";

const ACCESS: unknown[] = ["CreateAndJoinGroups", "JoinGroups", "None", "createandjoingroups", "", null, 2, { a: 1 }];
const TYPING: string[][] = [[], ["Alice"], ["Alice", "Bob"], ["Alice", "Bob", "Chloé"], ["Zoé", "Yann", "Xavier", "Willy", "Val"]];

const INPUTS: ParityInput<{ member: WtMemberDto; typing: string[]; syncPlayAccess: unknown }>[] = [];
let n = 0;
for (const online of [true, false]) {
  for (const playbackError of [false, true]) {
    for (const buffering of [false, true]) {
      for (const inPlayback of [false, true]) {
        INPUTS.push({
          name: `membre ${online ? "en ligne" : "hors ligne"}${playbackError ? ", en échec" : ""}${buffering ? ", charge" : ""}${inPlayback ? ", regarde" : ""}`,
          input: {
            member: { userId: `u${n}`, username: `nom-${n}`, hasAvatar: n % 2 === 0, online, inPlayback, buffering, playbackError, isHost: n === 0, joinedAt: n },
            typing: TYPING[n % TYPING.length],
            syncPlayAccess: ACCESS[n % ACCESS.length],
          },
        });
        n += 1;
      }
    }
  }
}

describe("présentation des membres — parité", () => {
  parityCases("watch_together/presentation.cases.json", INPUTS, ({ member, typing, syncPlayAccess }) => {
    const access = wtAccessFromSyncPlay(syncPlayAccess);
    return {
      status: wtMemberStatus(member),
      labelKey: wtMemberStatusLabelKey(member),
      typing: typingLabelKey(typing.map((username) => ({ username }))),
      access,
      mayCreate: wtMayCreate(access),
      mayJoin: wtMayJoin(access),
    };
  });
});
