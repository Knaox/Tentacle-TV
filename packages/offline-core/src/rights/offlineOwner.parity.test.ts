/**
 * Parité des droits du hors ligne avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rights/offline_owner.rs`) : le
 * propriétaire d'après le stockage de session, le droit `keepOffline`, ce que
 * l'interface montre, et le repli d'une session de profil sans connexion.
 */
import { describe } from "vitest";
import { enterProfile, type ActiveProfile, type KeyValueStore } from "@tentacle-tv/shared";
import type { ConnectivityState } from "../connectivity/connectivityMachine";
import {
  isProfileSessionIn, keepRightOf, offlineOwnerOf, offlineSessionFallback, offlineSurfaceOf,
  type KeepAbilitiesState, type KeepRight, type OfflineSessionFallbackInput, type OfflineSurfaceInput,
} from "./offlineOwner";

import { parityCases } from "@tentacle-tv/core/parity";

type Storage = Record<string, string>;
interface OwnerInput {
  storage: Storage;
}

const ACCOUNT_USER = JSON.stringify({ Id: "account-1", Name: "Compte" });
const MEMBER_USER = JSON.stringify({ Id: "member-1", Name: "Membre", Policy: { IsAdministrator: false } });
const MARKER = { id: "member-1", name: "Membre", kind: "member", color: "violet", imageTag: null, hasPin: true };

const USERS: Array<string | null> = [
  MEMBER_USER, ACCOUNT_USER, null, "", "null", "5", "\"x\"", "[]", "{}", "{\"Id\":\"\"}", "{\"Id\":5}", "{oops", " {\"Id\":\"member-1\"} ",
];
const TOKENS: Array<string | null> = ["member-token", "account-token", null, ""];
const MARKERS: Array<string | null> = [
  JSON.stringify(MARKER), null, "", "null", "{oops", "[]", "\"member-1\"",
  JSON.stringify({ ...MARKER, id: "" }),
  JSON.stringify({ ...MARKER, id: 7 }),
  JSON.stringify({ id: "member-1", name: "Membre", kind: "member" }),
  JSON.stringify({ ...MARKER, name: "", kind: "", color: "" }),
  JSON.stringify({ ...MARKER, id: "account-1" }),
  JSON.stringify({ ...MARKER, color: null }),
];
const STASHES: Array<string | null> = [
  JSON.stringify({ token: "account-token", user: ACCOUNT_USER, deviceId: "dev" }),
  JSON.stringify({ token: null, user: ACCOUNT_USER, deviceId: null, held: "server" }),
  JSON.stringify({ token: "account-token", user: ACCOUNT_USER, held: "server" }),
  JSON.stringify({ token: "account-token", user: ACCOUNT_USER, held: "page" }),
  null, "", "null", "{oops", "5", "\"x\"", "[]",
  JSON.stringify({ token: "", user: ACCOUNT_USER }),
  JSON.stringify({ user: ACCOUNT_USER }),
  JSON.stringify({ token: 5, user: ACCOUNT_USER }),
  JSON.stringify({ token: "account-token", user: { Id: "account-1" } }),
  JSON.stringify({ token: "account-token", user: "" }),
  JSON.stringify({ token: "account-token", user: "{oops" }),
  JSON.stringify({ token: "account-token", user: "{\"Id\":\"\"}" }),
];

function storageOf(token: string | null, user: string | null, marker: string | null, stash: string | null): Storage {
  const storage: Storage = {};
  if (token !== null) storage.tentacle_token = token;
  if (user !== null) storage.tentacle_user = user;
  if (marker !== null) storage.tentacle_profile_session = marker;
  if (stash !== null) storage.tentacle_account_session = stash;
  return storage;
}

const show = (value: string | null) => (value === null ? "absent" : JSON.stringify(value));
const OWNER_INPUTS: Array<{ name: string; input: OwnerInput }> = [];
// Chaque marque face à chaque réserve, la session active étant celle du profil.
MARKERS.forEach((marker, m) => STASHES.forEach((stash, s) => {
  const token = TOKENS[(m + s) % TOKENS.length]!;
  OWNER_INPUTS.push({ name: `marque ${show(marker)}, réserve ${show(stash)}, jeton ${show(token)}`, input: { storage: storageOf(token, MEMBER_USER, marker, stash) } });
}));
// Chaque compte actif face à chaque marque, la réserve étant saine.
USERS.forEach((user, u) => MARKERS.forEach((marker, m) => {
  const token = TOKENS[(u + m) % TOKENS.length]!;
  OWNER_INPUTS.push({ name: `compte ${show(user)}, marque ${show(marker)}, jeton ${show(token)}`, input: { storage: storageOf(token, user, marker, STASHES[m % 2]!) } });
}));
// Sans profil : le compte et son jeton, tels quels.
USERS.forEach((user) => TOKENS.forEach((token) => {
  OWNER_INPUTS.push({ name: `sans profil, compte ${show(user)}, jeton ${show(token)}`, input: { storage: storageOf(token, user, null, null) } });
}));
// Des stockages écrits par la vraie entrée dans un profil (membre, invité, navigateur).
for (const [kind, escrowed] of [["member", false], ["guest", false], ["member", true], ["guest", true]] as const) {
  const data = new Map<string, string>([["tentacle_token", "account-token"], ["tentacle_user", ACCOUNT_USER], ["tentacle_device_id_jf", "dev"]]);
  const store: KeyValueStore = { getItem: (key) => data.get(key) ?? null, setItem: (key, value) => void data.set(key, value), removeItem: (key) => void data.delete(key) };
  const profile: ActiveProfile = { id: `${kind}-1`, name: kind, kind, color: "violet", imageTag: null, hasPin: true };
  enterProfile(store, { token: `${kind}-token`, user: { id: profile.id, name: kind }, profile }, { escrowed });
  OWNER_INPUTS.push({ name: `entrée réelle dans un profil ${kind}${escrowed ? " (jeton chez le serveur)" : ""}`, input: { storage: Object.fromEntries(data) } });
}

const STATES: KeepAbilitiesState[] = [
  { kind: "legacy" }, { kind: "pending" }, { kind: "known", abilities: { keepOffline: true } }, { kind: "known", abilities: { keepOffline: false } },
];
const KEEP_INPUTS = STATES.flatMap((state) => [null, true, false].map((lastKnown) => ({
  name: `${JSON.stringify(state)}, dernier mot ${lastKnown}`, input: { state, lastKnown },
})));

const RIGHTS: KeepRight[] = ["granted", "refused", "legacy", "unknown"];
const BOOLS = [false, true];
const SURFACE_INPUTS: Array<{ name: string; input: OfflineSurfaceInput }> = [];
for (const profileSession of BOOLS) for (const keepRight of RIGHTS) for (const engineCanKeep of BOOLS) for (const hasContent of BOOLS) {
  SURFACE_INPUTS.push({ name: `profil ${profileSession}, droit ${keepRight}, moteur ${engineCanKeep}, contenu ${hasContent}`, input: { profileSession, keepRight, engineCanKeep, hasContent } });
}

const CONNECTIVITY: ConnectivityState[] = ["checking", "online", "offline-auto", "offline-manual"];
const FALLBACK_INPUTS: Array<{ name: string; input: OfflineSessionFallbackInput }> = [];
for (const profileSession of BOOLS) for (const connectivity of CONNECTIVITY) for (const accountRestorable of BOOLS) {
  FALLBACK_INPUTS.push({ name: `profil ${profileSession}, ${connectivity}, compte restituable ${accountRestorable}`, input: { profileSession, connectivity, accountRestorable } });
}

describe("droits du hors ligne — parité", () => {
  parityCases("offline/rights.offlineOwner.cases.json", OWNER_INPUTS, (input) => {
    const store = { getItem: (key: string) => input.storage[key] ?? null };
    return { owner: offlineOwnerOf(store), profileSession: isProfileSessionIn(store) };
  });
  parityCases("offline/rights.keepRight.cases.json", KEEP_INPUTS, (input) => keepRightOf(input.state, input.lastKnown));
  parityCases("offline/rights.offlineSurface.cases.json", SURFACE_INPUTS, offlineSurfaceOf);
  parityCases("offline/rights.sessionFallback.cases.json", FALLBACK_INPUTS, offlineSessionFallback);
});
