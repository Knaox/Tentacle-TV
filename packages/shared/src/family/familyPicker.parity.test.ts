/**
 * Parité des règles de « Qui regarde ? » hors des TV (plateformes, profil
 * retenu, choix de l'appareil) avec le cœur Rust (`family/picker.rs`,
 * `picker_device.rs`) — cas communs `core/parity/family/picker.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  DEFAULT_FAMILY_LAUNCH_SETTINGS, FAMILY_LAUNCH_ASK_PLATFORMS, isPickerPlatform, launchAskedOn,
  type FamilyDesktopLaunchPolicy, type FamilyLaunchAskPlatform, type FamilyLaunchSettings, type PickerProfileDto, type PickerProfilesDto,
} from "./familyPickerContract";
import {
  desktopLaunchPolicy, deviceProposes, launchAllowed, launchAskedByServer, pickerStayInitial, withDeviceChoice, type PickerDeviceChoice,
} from "./familyPickerDevice";
import { pickerStayChecked, pickerStayOf, pickerStayState, stayOverridesPicker, type PickerStay } from "./familyPickerStay";

type Listing = Pick<PickerProfilesDto, "profiles" | "currentProfileId" | "atLaunch"> & Partial<Pick<PickerProfilesDto, "launchPolicy" | "launchAsk">>;
type Op =
  | { op: "isPickerPlatform"; value?: unknown }
  | { op: "launchAskedOn"; settings: FamilyLaunchSettings; platform: FamilyLaunchAskPlatform }
  | { op: "stay"; listing: Listing; stay: PickerStay | null; now: number }
  | { op: "device"; listing: Listing; choice: PickerDeviceChoice; stay: PickerStay | null; legacy?: boolean; now: number };

const NOW = Date.parse("2026-11-12T15:00:00.000Z");
const INPUTS: ParityInput<Op>[] = [];
const add = (name: string, input: Op) => INPUTS.push({ name, input });

for (const value of ["desktop", "mobile", "web", "tv", "Desktop", "", 1, null]) add(`isPickerPlatform — ${JSON.stringify(value)}`, { op: "isPickerPlatform", value });
const SETTINGS: FamilyLaunchSettings[] = [
  DEFAULT_FAMILY_LAUNCH_SETTINGS,
  { enabled: false, platforms: { desktop: true, web: true, mobile: true, tv: true } },
  { enabled: true, platforms: { desktop: false, web: true, mobile: false, tv: true } },
];
SETTINGS.forEach((settings, index) => {
  for (const platform of FAMILY_LAUNCH_ASK_PLATFORMS) add(`launchAskedOn — réglage ${index}, ${platform}`, { op: "launchAskedOn", settings, platform });
});

// Seuls les champs que ces règles lisent : les cas communs restent légers.
const profile = (userId: string, hasPin: boolean, lockedUntil: string | null) => ({ userId, hasPin, lockedUntil }) as PickerProfileDto;
const PROFILES = [
  profile("moi", true, null),
  profile("lea", false, null),
  profile("tom", true, "2026-11-12T15:10:00.000Z"),
  profile("zoe", true, "2026-11-12T14:00:00.000Z"),
];
const STAYS: (PickerStay | null)[] = [
  null,
  { profileId: "moi", hasPin: true },
  { profileId: "moi", hasPin: false },
  { profileId: "lea", hasPin: false },
  { profileId: "tom", hasPin: true },
  { profileId: "zoe", hasPin: true },
  { profileId: "parti", hasPin: false },
];
const POLICIES: (FamilyDesktopLaunchPolicy | undefined)[] = [undefined, { mode: "choice", defaultOn: true }, { mode: "choice", defaultOn: false }, { mode: "off", defaultOn: true }];
const CHOICES: PickerDeviceChoice[] = ["unset", "ask", "stay"];

for (const currentProfileId of ["moi", "lea", "tom"]) {
  STAYS.forEach((stay, index) => {
    const listing: Listing = { profiles: PROFILES, currentProfileId, atLaunch: true };
    add(`profil retenu ${index}, en cours ${currentProfileId}`, { op: "stay", listing, stay, now: NOW });
  });
}
POLICIES.forEach((launchPolicy, at) => {
  for (const launchAsk of [undefined, true, false]) {
    for (const choice of CHOICES) {
      for (const stay of [STAYS[0], STAYS[1], STAYS[4], STAYS[6]]) {
        for (const atLaunch of at === 0 ? [true, false] : [true]) {
          const listing: Listing = { profiles: PROFILES, currentProfileId: "moi", atLaunch, ...(launchPolicy && { launchPolicy }), ...(launchAsk !== undefined && { launchAsk }) };
          const legacy = launchAsk === undefined && choice === "ask" ? false : undefined;
          add(`appareil — cas ${INPUTS.length}`, { op: "device", listing, choice, stay, ...(legacy !== undefined && { legacy }), now: NOW });
        }
      }
    }
  }
});

function run(input: Op): unknown {
  switch (input.op) {
    case "isPickerPlatform": return isPickerPlatform(input.value);
    case "launchAskedOn": return launchAskedOn(input.settings, input.platform);
    case "stay": return {
      state: input.stay ? pickerStayState(input.listing, input.stay, input.now) : null,
      overrides: stayOverridesPicker(input.listing, input.stay, input.now),
      checked: pickerStayChecked(input.listing, input.stay, input.now),
      of: input.listing.profiles.map(pickerStayOf),
    };
    case "device": return {
      policy: desktopLaunchPolicy(input.listing),
      allowed: launchAllowed(input.listing),
      askedByServer: launchAskedByServer(input.listing, input.legacy),
      proposes: deviceProposes(input.listing, input.choice),
      atLaunch: withDeviceChoice(input.listing, input.choice).atLaunch,
      stayInitial: pickerStayInitial(input.listing, input.choice, input.stay, input.now),
    };
  }
}

describe("« Qui regarde ? » hors des TV — parité", () => {
  parityCases("family/picker.cases.json", INPUTS, run);
});
