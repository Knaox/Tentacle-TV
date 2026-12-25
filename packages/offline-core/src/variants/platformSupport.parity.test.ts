/**
 * Parité de ce que lisent les moteurs du mobile avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/variants/platform_support.rs`) :
 * les tables, leur réunion, et la lecture d'un conteneur à jetons.
 */
import { describe } from "vitest";
import {
  ANDROID_LOCAL_SUPPORT, ANDROID_MPV_SUPPORT, ANDROID_NATIVE_SUPPORT, IOS_LOCAL_SUPPORT, IOS_MPV_SUPPORT, IOS_NATIVE_SUPPORT,
  supportList, supportsToken, unionSupport, type PlatformMediaSupport,
} from "./platformSupport";

import { parityCases } from "@tentacle-tv/core/parity";

/** Un support à plat : ses ensembles en listes, dans l'ordre d'insertion. */
interface Flat {
  containers: string[];
  videoCodecs: string[];
  audioCodecs: string[];
  subtitleCodecs: string[];
  deinterlaces: boolean;
}
const flat = (support: PlatformMediaSupport): Flat => ({
  containers: [...support.containers], videoCodecs: [...support.videoCodecs], audioCodecs: [...support.audioCodecs],
  subtitleCodecs: [...support.subtitleCodecs], deinterlaces: support.deinterlaces,
});
const sets = (support: Flat): PlatformMediaSupport => ({
  containers: new Set(support.containers), videoCodecs: new Set(support.videoCodecs), audioCodecs: new Set(support.audioCodecs),
  subtitleCodecs: new Set(support.subtitleCodecs), deinterlaces: support.deinterlaces,
});

const TABLES: Record<string, PlatformMediaSupport> = {
  IOS_NATIVE_SUPPORT, IOS_MPV_SUPPORT, ANDROID_NATIVE_SUPPORT, ANDROID_MPV_SUPPORT, IOS_LOCAL_SUPPORT, ANDROID_LOCAL_SUPPORT,
};
const TABLE_INPUTS = Object.keys(TABLES).map((table) => ({ name: table, input: { table } }));

const BARE: Flat = { containers: [], videoCodecs: ["x"], audioCodecs: ["a", "b"], subtitleCodecs: [], deinterlaces: false };
const SUPPORTS: Flat[] = [...Object.values(TABLES).map(flat), BARE, { ...BARE, containers: ["mkv", "x"], audioCodecs: ["b", "c", "a"], deinterlaces: true }];
const UNION_INPUTS: Array<{ name: string; input: { a: Flat; b: Flat } }> = [];
SUPPORTS.forEach((a, i) => SUPPORTS.forEach((b, j) => UNION_INPUTS.push({ name: `réunion ${i} ∪ ${j}`, input: { a, b } })));

const VALUES: Array<string | null> = [null, "", "mp4", "MP4", "mov,mp4,m4a,3gp", " mkv ", "m4a,3gp", ",", "mkv,", "x, MP4 ,y", "mp4x", " webm\t", "3GP", "matroska,webm", "mp 4"];
const TOKEN_INPUTS: Array<{ name: string; input: { values: string[]; value: string | null } }> = [];
for (const values of [flat(IOS_NATIVE_SUPPORT).containers, flat(ANDROID_NATIVE_SUPPORT).containers, flat(IOS_MPV_SUPPORT).containers, [], ["", "mp4"]]) {
  for (const value of VALUES) TOKEN_INPUTS.push({ name: `${JSON.stringify(value)} parmi ${values.join(",")}`, input: { values, value } });
}

describe("moteurs du mobile — parité", () => {
  parityCases("offline/variants.platformTables.cases.json", TABLE_INPUTS, (input) => {
    const support = flat(TABLES[input.table]!);
    return { support, containers: supportList(TABLES[input.table]!.containers), audio: supportList(TABLES[input.table]!.audioCodecs) };
  });
  parityCases("offline/variants.unionSupport.cases.json", UNION_INPUTS, (input) => flat(unionSupport(sets(input.a), sets(input.b))));
  parityCases("offline/variants.supportsToken.cases.json", TOKEN_INPUTS, (input) => supportsToken(new Set(input.values), input.value ?? undefined));
});
