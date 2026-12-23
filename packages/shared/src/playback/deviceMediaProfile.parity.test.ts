/**
 * Parité du profil d'appareil avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/media_profile{,_parse}.rs`) :
 * le profil rendu par le module natif, vérifié, et le décodeur d'un codec —
 * cas communs `core/parity/playback/device.*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { hardwareDecoder, parseDeviceMediaProfile, type DeviceMediaProfile } from "./deviceMediaProfile";
import { BCM7271_PROFILE, SHIELD_PRO_2019_PROFILE } from "./simulatedDeviceProfiles";

/** Ce que le Rust lira : le JSON de l'entrée, rien de plus (`undefined` y disparaît). */
const json = <T>(value: T): T => JSON.parse(JSON.stringify(value)) as T;

/** Un appareil MINIMAL, base des formes cassées : les vrais profils, recopiés dans chaque cas, pèseraient trop. */
const MINI: DeviceMediaProfile = {
  version: 1, source: "simulated", name: "mini", sdk: 30,
  video: [{
    codec: "hevc", decoder: "mini.hevc", profiles: ["Main 10"], maxLevel: 153, maxWidth: 3840, maxHeight: 2160,
    sizes: [{ width: 3840, height: 2160, maxFrameRate: 60 }], tenBit: true, hdr10: true, hdr10Plus: false,
  }],
  hdr: { display: { hdr10: true, hdr10Plus: false, hlg: false, dolbyVision: true }, dolbyVisionProfiles: [5] },
  audio: { passthrough: ["ac3"], decoded: ["aac"], maxPcmChannels: 2 },
  display: { width: 1920, height: 1080, refreshRate: 60, maxWidth: 3840, maxHeight: 2160 },
};

const RAW: ParityInput<unknown>[] = [];
const add = (name: string, value: unknown) => RAW.push({ name, input: json(value) });

/** Ce qu'un champ mal formé peut porter. */
const JUNK: Array<[string, unknown]> = [
  ["null", null], ["0", 0], ["1", 1], ["chaîne", "x"], ["vrai", true], ["tableau vide", []], ["objet vide", {}], ["tableau d'objets", [{}]],
];

for (const [label, value] of [...JUNK, ["2", 2], ["texte 1", "1"], ["tableau du profil", [BCM7271_PROFILE]]] as Array<[string, unknown]>) {
  add(`brut : ${label}`, value);
}
add("BCM7271 tel quel", BCM7271_PROFILE);
add("Shield telle quelle", SHIELD_PRO_2019_PROFILE);
add("BCM7271 natif", { ...BCM7271_PROFILE, source: "native" });

// Chaque champ de tête, absent puis mal formé.
add("mini tel quel", MINI);
for (const key of Object.keys(MINI) as Array<keyof DeviceMediaProfile>) {
  add(`${key} absent`, { ...MINI, [key]: undefined });
  for (const [label, value] of JUNK) add(`${key} : ${label}`, { ...MINI, [key]: value });
}
for (const version of [2, 1.5, "1", -1]) add(`version ${JSON.stringify(version)}`, { ...MINI, version });
for (const source of ["simulated", "native", "SIMULATED", " simulated", ""]) add(`source ${JSON.stringify(source)}`, { ...MINI, source });
for (const sdk of [30.5, -3, "30"]) add(`sdk ${JSON.stringify(sdk)}`, { ...MINI, sdk });

/** Les décodeurs qu'un module natif pourrait rendre, du bien formé au n'importe quoi. */
const DECODERS: unknown[] = [
  null, 0, "hevc", true, [], [{ codec: "hevc" }], {}, { nope: true }, { codec: 5 }, { codec: null }, { codec: ["hevc"] },
  { codec: "HEVC" }, { codec: "" }, { codec: "Hevc", decoder: 7 }, { codec: "h264", decoder: "OMX.x.decoder", profiles: "High" },
  { codec: "h264", profiles: ["High", 5, null, "Main", ["x"], {}, ""] },
  { codec: "vp9", maxLevel: 0 }, { codec: "vp9", maxLevel: -1 }, { codec: "vp9", maxLevel: "51" }, { codec: "vp9", maxLevel: 51.5 },
  { codec: "vp9", maxLevel: null }, { codec: "vp9", maxLevel: true }, { codec: "vp9", maxLevel: 153 },
  { codec: "av1", maxWidth: "3840", maxHeight: null }, { codec: "av1", maxWidth: 3840.5, maxHeight: -2160 },
  { codec: "av1", sizes: "x" }, { codec: "av1", sizes: {} }, { codec: "av1", sizes: [] },
  {
    codec: "av1",
    sizes: [
      null, 1, "x", [], [1, 2], {}, { width: 1280 }, { width: "1280", height: 720, maxFrameRate: 60 },
      { width: 1920, height: 1080, maxFrameRate: 59.94, extra: 1 }, { width: null, height: true, maxFrameRate: [] },
    ],
  },
  { codec: "hevc", tenBit: true, hdr10: 1, hdr10Plus: "true" }, { codec: "hevc", tenBit: "true", hdr10: true, hdr10Plus: true },
  { codec: "hevc", tenBit: false, hdr10: null, hdr10Plus: 0 }, { codec: "hevc", tenBit: [true], hdr10: {}, hdr10Plus: true },
  { codec: "MPEG2Video", decoder: "", profiles: [], maxLevel: 8, maxWidth: 1920, maxHeight: 1088, sizes: [{ width: 1920, height: 1080, maxFrameRate: 0 }] },
  { codec: "İ" }, { codec: "ΣΊΣΥΦΟΣ" }, { codec: "STRASSE ẞ" },
];
DECODERS.forEach((decoder, index) => add(`décodeur ${index} : ${JSON.stringify(decoder)}`, { ...MINI, video: [decoder] }));
add("tous les décodeurs à la fois", { ...MINI, video: DECODERS });

const HDRS: unknown[] = [
  [], [1], {}, { display: null }, { display: [] }, { display: "x" }, { display: 1 },
  { display: { hdr10: true, hdr10Plus: 1, hlg: "true", dolbyVision: true } },
  { display: { hdr10: false, hlg: true }, dolbyVisionProfiles: [5, "8", null, 7.5, true, [5], {}, 0, -1] },
  { dolbyVisionProfiles: "5" }, { dolbyVisionProfiles: {} }, { dolbyVisionProfiles: [4, 5, 8, 9] },
  { display: { dolbyVision: true, hdr10Plus: true }, dolbyVisionProfiles: [] },
];
HDRS.forEach((hdr, index) => add(`hdr ${index} : ${JSON.stringify(hdr)}`, { ...MINI, hdr }));

const AUDIOS: unknown[] = [
  [], ["ac3"], {}, { passthrough: "ac3" }, { passthrough: {} },
  { passthrough: ["AC3", "ac3", "mpegh", 5, null, "eac3-joc", "dtshd", "ac3", " dts", "truehd", "dts", "eac3", "EAC3-JOC", ["dts"]] },
  { decoded: ["AAC", 5, null, "TrueHD", "", "aac", ["x"], "E-AC-3", "ÉAC3"] }, { decoded: "aac" }, { decoded: {} },
  { maxPcmChannels: "8" }, { maxPcmChannels: 0 }, { maxPcmChannels: null }, { maxPcmChannels: 7.1 }, { maxPcmChannels: -2 },
  { passthrough: [], decoded: [], maxPcmChannels: 8 },
];
AUDIOS.forEach((audio, index) => add(`son ${index} : ${JSON.stringify(audio)}`, { ...MINI, audio }));

const DISPLAYS: unknown[] = [
  [], [1920, 1080], {}, { width: "1920" }, { width: 1920, height: 1080, refreshRate: 59.94, maxWidth: 3840, maxHeight: 2160 },
  { width: null, height: true, refreshRate: [], maxWidth: {}, maxHeight: -1 }, { refreshRate: 23.976 }, { maxHeight: 4320, extra: "x" },
];
DISPLAYS.forEach((display, index) => add(`écran ${index} : ${JSON.stringify(display)}`, { ...MINI, display }));

/** Des appareils de bord : codec en double (le premier gagne), aucun décodeur. */
const DUPLICATES: DeviceMediaProfile = {
  ...BCM7271_PROFILE,
  name: "doublons",
  video: [...BCM7271_PROFILE.video, { ...BCM7271_PROFILE.video[0], decoder: "second.hevc", tenBit: false }, { ...BCM7271_PROFILE.video[1], codec: "AV1" }],
};
const PROFILES: DeviceMediaProfile[] = [BCM7271_PROFILE, SHIELD_PRO_2019_PROFILE, DUPLICATES, MINI, { ...MINI, name: "sans décodeur", video: [] }];
const CODECS = ["hevc", "HEVC", "Hevc", "h264", "av1", "AV1", "vp9", "", "mpeg2video", "VC1", "hevc ", "vp8", "mpeg4", "h265"];

const DECODER_INPUTS: ParityInput<{ profile: DeviceMediaProfile; codec: string }>[] = [];
PROFILES.forEach((profile, profileIndex) => {
  // Les vrais profils pèsent lourd : un codec sur deux, décalé d'un profil à l'autre ; les petits, tous.
  CODECS.forEach((codec, codecIndex) => {
    if (profile.video.length > 1 && (codecIndex + profileIndex) % 2 !== 0) return;
    DECODER_INPUTS.push({ name: `${profile.name} · ${JSON.stringify(codec)}`, input: { profile, codec } });
  });
});

describe("profil d'appareil — parité", () => {
  parityCases("playback/device.mediaProfile.cases.json", RAW, (raw) => parseDeviceMediaProfile(raw));
  parityCases("playback/device.hardwareDecoder.cases.json", DECODER_INPUTS, ({ profile, codec }) => hardwareDecoder(profile, codec));
});
