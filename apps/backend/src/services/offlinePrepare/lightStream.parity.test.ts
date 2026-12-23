/**
 * Parité des paliers de l'Allégé et des droits de garder hors ligne avec le
 * cœur Rust (`core/crates/tentacle-core/src/offline/direct/{light,policy}.rs`).
 * En direct de Jellyfin, c'est le cœur qui applique ces règles : elles
 * doivent rendre ce que rend le serveur.
 */
import { describe, vi } from "vitest";
import { lightStreamParams, parseLightRequest, presetsFor } from "./lightStream";
import { capabilitiesFromPolicy, isLibraryAllowed, normalizeGuid, type DownloadPolicySnapshot } from "../jellyfinPolicy";

// Les règles éprouvées ici sont pures ; leur module importe la configuration (donc la base) : on la coupe.
vi.mock("../configStore", () => ({ getJellyfinUrl: () => null }));
vi.mock("../jellyfinIdentity", () => ({ buildAuthHeader: () => "", deviceIdForSync: () => "" }));

import { parityCases } from "@tentacle-tv/core/parity";

const ITEM = "0123456789abcdef0123456789abcdef";
const SOURCE = "fedcba98-7654-3210-fedc-ba9876543210";
const SESSION = { playSessionId: "0a1b2c3d4e5f60718293a4b5c6d7e8f9", deviceId: "tentacle-dl-0a1b2c3d" };

interface LightInput { itemId: string; query: Record<string, string> }
const QUERIES: Record<string, string>[] = [
  {}, { preset: "p1080" }, { preset: "p720" }, { preset: "p480" }, { preset: "pmax" }, { preset: "p2160" }, { preset: "" },
  { preset: "p720", mediaSourceId: SOURCE }, { preset: "pmax", mediaSourceId: ITEM }, { mediaSourceId: "pas-un-identifiant" },
  { mediaSourceId: "" }, { audioStreamIndex: "2" }, { audioStreamIndex: "0", burnSubtitleIndex: "5" },
  { audioStreamIndex: "999" }, { audioStreamIndex: "1000" }, { audioStreamIndex: "-1" }, { audioStreamIndex: "-0" },
  { audioStreamIndex: " 7" }, { audioStreamIndex: "7abc" }, { audioStreamIndex: "abc" }, { audioStreamIndex: "" },
  { audioStreamIndex: "1e3" }, { audioStreamIndex: "+3" }, { audioStreamIndex: "3.9" }, { audioStreamIndex: "00012" },
  { audioStreamIndex: "99999999999999999999" }, { burnSubtitleIndex: "3" }, { burnSubtitleIndex: "x" },
  { preset: "pmax", mediaSourceId: SOURCE, audioStreamIndex: "1", burnSubtitleIndex: "4" },
];
const ITEMS = [ITEM, SOURCE, "0123456789ABCDEF0123456789abcdef", "court", "", `${ITEM}0000`, `${ITEM}00000`, "0123456789abcdef0123456789abcdeg", "../../etc/passwd"];
const LIGHT_INPUTS: Array<{ name: string; input: LightInput }> = [];
for (const query of QUERIES) LIGHT_INPUTS.push({ name: `titre valide · ${JSON.stringify(query)}`, input: { itemId: ITEM, query } });
for (const itemId of ITEMS) LIGHT_INPUTS.push({ name: `titre « ${itemId} »`, input: { itemId, query: { preset: "p720" } } });

/** Les 64 combinaisons de droits, avec des listes de bibliothèques qui tournent. */
const FOLDERS = [[], ["AAAAAAAA-0000-0000-0000-000000000001"], ["aaaaaaaa000000000000000000000001", "bbbbbbbb000000000000000000000002"]];
const LIBRARIES = ["aaaaaaaa000000000000000000000001", "bbbbbbbb000000000000000000000002", "cccccccc000000000000000000000003"];
const POLICY_INPUTS: Array<{ name: string; input: { policy: DownloadPolicySnapshot | null; libraryId: string; guid: string } }> = [];
for (let bits = 0; bits < 64; bits++) {
  const policy: DownloadPolicySnapshot = {
    enableContentDownloading: (bits & 1) !== 0, enableMediaConversion: (bits & 2) !== 0,
    enableVideoPlaybackTranscoding: (bits & 4) !== 0, enableAudioPlaybackTranscoding: (bits & 8) !== 0,
    enablePlaybackRemuxing: (bits & 16) !== 0, enableAllFolders: (bits & 32) !== 0,
    enabledFolders: FOLDERS[bits % 3].map(normalizeGuid), blockedMediaFolders: FOLDERS[(bits >> 2) % 3].map(normalizeGuid),
  };
  POLICY_INPUTS.push({ name: `droits ${bits.toString(2).padStart(6, "0")}`, input: { policy, libraryId: LIBRARIES[bits % 3], guid: FOLDERS[1][0] } });
}
POLICY_INPUTS.push({ name: "politique illisible", input: { policy: null, libraryId: LIBRARIES[0], guid: "ABCDEF-12-34" } });

describe("hors ligne en direct — parité avec le serveur", () => {
  parityCases("offline/direct.light.cases.json", LIGHT_INPUTS, ({ itemId, query }) => {
    const request = parseLightRequest(itemId, query);
    if (!request) return null;
    return {
      presetId: request.presetId, mediaSourceId: request.mediaSourceId,
      audioStreamIndex: request.audioStreamIndex, burnSubtitleIndex: request.burnSubtitleIndex,
      streamQuery: lightStreamParams(request, SESSION).toString(),
    };
  });

  parityCases("offline/direct.policy.cases.json", POLICY_INPUTS, ({ policy, libraryId, guid }) => {
    const capabilities = capabilitiesFromPolicy(policy);
    return {
      capabilities, presets: presetsFor(capabilities),
      libraryAllowed: policy ? isLibraryAllowed(policy, libraryId) : false, normalizedGuid: normalizeGuid(guid),
    };
  });
});
