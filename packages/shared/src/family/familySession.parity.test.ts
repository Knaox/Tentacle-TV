/**
 * Parité du lancement de « Qui regarde ? » (bureau, mobile) et de la session
 * de profil avec le cœur Rust (`family/picker_launch.rs`, `mobile.rs`,
 * `profile_session.rs`) — cas communs `core/parity/family/session.cases.json`.
 * Ce que la session ÉCRIT se compare à l'octet près.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { FamilyCapability } from "./familyContract";
import {
  mobileLaunchAsked, mobileProfileLaunch, mobileProposesAtLaunch, mobileStayInitial, readMobileLaunchChoice, writeMobileLaunchChoice,
} from "./familyMobileLaunch";
import {
  canSwitchMobileProfile, mobileMemoryKey, mobileProfilesEnabled, mobileStayIsStale, pendingInvitationCount, readMobileStay, writeMobileStay,
} from "./familyMobileProfiles";
import { currentPickerProfile, isPickerProfileLocked, personalPickerProfile, pickerLaunch, pickerShowsPinLock, showPickerAtLaunch } from "./familyPickerClient";
import type { PickerProfileDto, PickerProfilesDto } from "./familyPickerContract";
import type { PickerDeviceChoice } from "./familyPickerDevice";
import type { PickerStay } from "./familyPickerStay";
import {
  accountEscrowedIn, accountSessionIn, accountTokenIn, accountUserIdIn, activeProfileOf, enterProfile, forgetProfileSession,
  profileMarkerIn, profileUserRecord, returnToAccount, storedUserIdOf, type ProfileGrant,
} from "./profileSessionStore";

type Listing = Pick<PickerProfilesDto, "profiles" | "currentProfileId" | "atLaunch" | "pickerRequired" | "account"> & Partial<Pick<PickerProfilesDto, "launchAsk">>;
interface Keys { token: string | null; user: string | null; accountSession: string | null; profileSession: string | null; deviceId: string | null }
type Op =
  | { op: "launch"; listing: Listing; held: { profileId: string } | null; stay: PickerStay | null; now: number }
  | { op: "pinLock"; userId: string; hasPin: boolean; opensWithoutPin: (string | null)[] }
  | { op: "mobileGate"; capable: boolean; familyVersion?: number; offline: boolean; hasAccountSession: boolean; pickerRequired?: boolean }
  | { op: "memoryKey"; serverUrl: string; accountId: string }
  | { op: "mobileStay"; raw: string | null; serverUrl: string; accountId: string; stay: PickerStay | null }
  | { op: "mobileChoice"; raw: string | null; serverUrl: string; accountId: string; choice: PickerDeviceChoice }
  | { op: "mobileLaunch"; listing: Listing; held: { profileId: string } | null; choice: PickerDeviceChoice; lastPicked: PickerStay | null; now: number; capable: boolean }
  | { op: "invitations"; expiresAt: string[]; now: number }
  | { op: "sessionRead"; keys: Keys }
  | { op: "enter"; keys: Keys; grant: ProfileGrant; escrowed: boolean }
  | { op: "return"; keys: Keys; restoredToken?: string };

const NOW = Date.parse("2026-11-12T15:00:00.000Z");
const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

const profile = (userId: string, hasPin: boolean, lockedUntil: string | null) => ({ userId, hasPin, lockedUntil, personal: userId === "moi" }) as PickerProfileDto;
const PROFILES = [profile("moi", true, null), profile("lea", false, null), profile("tom", true, "2026-11-12T15:10:00.000Z")];
const STAYS: (PickerStay | null)[] = [null, { profileId: "moi", hasPin: true }, { profileId: "lea", hasPin: false }, { profileId: "tom", hasPin: true }, { profileId: "parti", hasPin: false }];
const HELD = [null, { profileId: "lea" }, { profileId: "tom" }];

for (const currentProfileId of ["moi", "lea", "tom"]) {
  for (const atLaunch of [true, false]) {
    for (const pickerRequired of [true, false]) {
      for (const launchAsk of [undefined, false]) {
        const listing: Listing = { profiles: PROFILES, currentProfileId, atLaunch, pickerRequired, account: { userId: "moi", name: "Moi" }, ...(launchAsk !== undefined && { launchAsk }) };
        STAYS.forEach((stay, s) => {
          const held = HELD[(INPUTS.length + s) % HELD.length];
          if (launchAsk === undefined) add(`lancement — cas ${INPUTS.length}`, { op: "launch", listing, held, stay, now: NOW });
          for (const choice of ["unset", "ask", "stay"] as const) {
            if ((INPUTS.length + s) % 2 === 0) add(`lancement mobile — cas ${INPUTS.length}`, { op: "mobileLaunch", listing, held, choice, lastPicked: stay, now: NOW, capable: launchAsk !== undefined || s % 2 === 0 });
          }
        });
      }
    }
  }
}
for (const hasPin of [true, false]) {
  for (const opensWithoutPin of [[], [null], ["0F8F-AD5B"], ["autre", null, "0f8fad5b"]]) add(`cadenas — code ${hasPin}, ${JSON.stringify(opensWithoutPin)}`, { op: "pinLock", userId: "0f8fad5b", hasPin, opensWithoutPin });
}
for (const capable of [true, false]) {
  for (const familyVersion of [undefined, 0, 1, 2]) {
    for (const offline of [true, false]) {
      for (const hasAccountSession of [true, false]) {
        for (const pickerRequired of [undefined, true, false]) add(`porte du mobile — cas ${INPUTS.length}`, { op: "mobileGate", capable, ...(familyVersion !== undefined && { familyVersion }), offline, hasAccountSession, ...(pickerRequired !== undefined && { pickerRequired }) });
      }
    }
  }
}
const SERVER = "https://Tentacle.Example.test///";
const ACCOUNT = "0F8FAD5B-D9CB-469F-A165-70867728950E";
for (const [serverUrl, accountId] of [[SERVER, ACCOUNT], ["http://a/b/", "x"], ["", ""], ["É//", "É-é"]] as const) add(`clé de mémoire — « ${serverUrl} »`, { op: "memoryKey", serverUrl, accountId });
const key = mobileMemoryKey(SERVER, ACCOUNT);
const RAW_STAYS = [
  null, "", "pas du json", "[]", "{}",
  JSON.stringify({ [key]: { profileId: "lea", hasPin: false }, "autre|x": { profileId: "tom", hasPin: true } }),
  JSON.stringify({ "autre|x": { profileId: "tom", hasPin: true }, abime: { profileId: "", hasPin: true }, [key]: { profileId: "lea", hasPin: "non" }, "2": { profileId: "z", hasPin: false } }),
];
RAW_STAYS.forEach((raw, index) => {
  for (const stay of [null, { profileId: "zoé\"", hasPin: true }]) add(`profil retenu du mobile — mémoire ${index}, ${stay ? "retenir" : "oublier"}`, { op: "mobileStay", raw, serverUrl: SERVER, accountId: ACCOUNT, stay });
});
const RAW_CHOICES = [null, "x", "[]", JSON.stringify({ [key]: "stay", "autre|x": "ask", abime: "unset", "7": "ask" }), JSON.stringify({ "autre|x": "stay" })];
RAW_CHOICES.forEach((raw, index) => {
  for (const choice of ["unset", "ask", "stay"] as const) add(`choix du mobile — mémoire ${index}, ${choice}`, { op: "mobileChoice", raw, serverUrl: SERVER, accountId: ACCOUNT, choice });
});
add("invitations en attente", { op: "invitations", expiresAt: ["2026-11-12T15:00:00.001Z", "2026-11-12T15:00:00.000Z", "2026-11-13T00:00:00Z", "pas une date"], now: NOW });
add("invitations en attente — aucune", { op: "invitations", expiresAt: [], now: NOW });

const user = (id: string, name: string) => JSON.stringify({ Id: id, Name: name, Policy: { IsAdministrator: true } });
const active = (id: string, extra: object = {}) => JSON.stringify({ id, name: "Léa", kind: "member", color: "teal", imageTag: null, hasPin: false, ...extra });
const stash = (value: object) => JSON.stringify(value);
const KEYS: Keys[] = [
  { token: null, user: null, accountSession: null, profileSession: null, deviceId: null },
  { token: "jeton-moi", user: user("moi", "Moi"), accountSession: null, profileSession: null, deviceId: "appareil-moi" },
  { token: "jeton-moi", user: user("moi", "Moi"), accountSession: null, profileSession: null, deviceId: null },
  { token: "", user: user("moi", "Moi"), accountSession: null, profileSession: null, deviceId: "" },
  { token: "jeton-lea", user: user("lea", "Léa"), accountSession: stash({ token: "jeton-moi", user: user("moi", "Moi"), deviceId: "appareil-moi" }), profileSession: active("lea"), deviceId: "appareil-lea" },
  { token: "jeton-lea", user: user("lea", "Léa"), accountSession: stash({ token: null, user: user("moi", "Moi"), deviceId: null, held: "server" }), profileSession: active("lea", { hasPin: true, photoEditable: true, imageTag: "abc" }), deviceId: null },
  { token: "jeton-moi", user: user("moi", "Moi"), accountSession: stash({ token: "vieux", user: user("vieux", "Vieux"), deviceId: null }), profileSession: active("lea"), deviceId: "appareil-moi" },
  { token: "jeton-lea", user: user("lea", "Léa"), accountSession: "{abîmé", profileSession: active("lea"), deviceId: null },
  { token: "jeton-lea", user: user("lea", "Léa"), accountSession: stash({ token: "", user: user("moi", "Moi") }), profileSession: "pas du json", deviceId: null },
  { token: "jeton-lea", user: "null", accountSession: stash({ user: 3 }), profileSession: JSON.stringify({ id: "", name: "x", kind: "guest", color: "red" }), deviceId: null },
  { token: "jeton", user: JSON.stringify({ Id: 4 }), accountSession: "[]", profileSession: "[]", deviceId: null },
];
const grantOf = (userName: string, imageTag: string | null): ProfileGrant => ({
  token: "jeton-tom", user: { id: "tom", name: userName },
  profile: activeProfileOf({ userId: "tom", kind: "guest", name: "Tom \"le\" petit", color: "amber", hasPin: true, imageTag, lockedUntil: null, createdBy: "moi", personal: false, photoEditable: imageTag === null } as PickerProfileDto),
});
KEYS.forEach((keys, index) => {
  add(`session — lecture ${index}`, { op: "sessionRead", keys });
  for (const escrowed of [false, true]) add(`session — entrer dans un profil, clés ${index}, réserve du serveur ${escrowed}`, { op: "enter", keys, grant: grantOf(escrowed ? "" : "Tom", escrowed ? "étiquette" : null), escrowed });
  add(`session — revenir au compte, clés ${index}`, { op: "return", keys });
  add(`session — revenir au compte avec le jeton rendu, clés ${index}`, { op: "return", keys, restoredToken: "jeton-rendu" });
});

/** Un stockage en mémoire qui note ce qu'on y écrit, dans l'ordre. */
function storeOf(keys: Keys) {
  const NAMES = { token: "tentacle_token", user: "tentacle_user", accountSession: "tentacle_account_session", profileSession: "tentacle_profile_session", deviceId: "tentacle_device_id_jf" } as const;
  const kept = new Map<string, string>();
  for (const name of Object.keys(NAMES) as (keyof Keys)[]) if (keys[name] !== null) kept.set(NAMES[name], keys[name] as string);
  const writes: { key: string; value: string | null }[] = [];
  return {
    writes,
    getItem: (name: string) => kept.get(name) ?? null,
    setItem: (name: string, value: string) => { kept.set(name, value); writes.push({ key: name, value }); },
    removeItem: (name: string) => { kept.delete(name); writes.push({ key: name, value: null }); },
  };
}

function run(input: Op): unknown {
  switch (input.op) {
    case "launch": return {
      launch: pickerLaunch(input.listing, input.held, input.stay, input.now), shows: showPickerAtLaunch(input.listing),
      personal: personalPickerProfile(input.listing)?.userId ?? null, current: currentPickerProfile(input.listing)?.userId ?? null,
      locked: input.listing.profiles.map((entry) => isPickerProfileLocked(entry, input.now)),
    };
    case "pinLock": return pickerShowsPinLock({ userId: input.userId, hasPin: input.hasPin }, input.opensWithoutPin);
    case "mobileGate": {
      const family: FamilyCapability | undefined = input.familyVersion === undefined ? undefined : { v: input.familyVersion, enabled: true, guests: true };
      const gate = { capable: input.capable, family, offline: input.offline, hasAccountSession: input.hasAccountSession };
      return { enabled: mobileProfilesEnabled(gate), canSwitch: canSwitchMobileProfile(gate, input.pickerRequired === undefined ? null : { pickerRequired: input.pickerRequired }) };
    }
    case "memoryKey": return mobileMemoryKey(input.serverUrl, input.accountId);
    case "mobileStay": return { read: readMobileStay(input.raw, input.serverUrl, input.accountId), written: writeMobileStay(input.raw, input.serverUrl, input.accountId, input.stay) };
    case "mobileChoice": return {
      read: readMobileLaunchChoice(input.raw, input.serverUrl, input.accountId), written: writeMobileLaunchChoice(input.raw, input.serverUrl, input.accountId, input.choice),
      proposes: mobileProposesAtLaunch(input.choice),
    };
    case "mobileLaunch": {
      const asked = mobileLaunchAsked(input.listing, input.capable);
      return {
        asked, launch: mobileProfileLaunch(input.listing, input.held, input.choice, input.lastPicked, input.now, asked),
        stayInitial: mobileStayInitial(input.listing, input.choice, input.lastPicked, input.now, asked), stale: mobileStayIsStale(input.listing, input.lastPicked, input.now),
      };
    }
    case "invitations": return pendingInvitationCount(input.expiresAt.map((expiresAt) => ({ expiresAt })) as never, input.now);
    case "sessionRead": {
      const store = storeOf(input.keys);
      const marker = profileMarkerIn(store);
      const kept = marker.profile && { id: marker.profile.id, name: marker.profile.name, kind: marker.profile.kind, color: marker.profile.color, imageTag: marker.profile.imageTag, hasPin: marker.profile.hasPin, ...(typeof marker.profile.photoEditable === "boolean" && { photoEditable: marker.profile.photoEditable }) };
      return {
        marker: { state: marker.state, profile: kept }, escrowed: accountEscrowedIn(store), accountSession: accountSessionIn(store), accountToken: accountTokenIn(store),
        accountUserId: accountUserIdIn(store), userId: storedUserIdOf(input.keys.user), forget: (forgetProfileSession(store), store.writes),
      };
    }
    case "enter": {
      const store = storeOf(input.keys);
      const entered = enterProfile(store, input.grant, { escrowed: input.escrowed });
      return { writes: entered ? store.writes : null, record: profileUserRecord(input.grant) };
    }
    case "return": {
      const store = storeOf(input.keys);
      return returnToAccount(store, input.restoredToken) ? store.writes : null;
    }
  }
}

describe("lancement de « Qui regarde ? » et session de profil — parité", () => {
  parityCases("family/session.cases.json", INPUTS, run);
});
