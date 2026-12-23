/**
 * Parité de « Wi-Fi seulement » avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/connectivity/wifi_only.rs`) :
 * le réseau à croire, et ce qu'il impose aux transferts — toutes les entrées.
 */
import { describe } from "vitest";
import type { NetworkType } from "./networkLink";
import { preferDefaultNetwork, wifiOnlyAction, type WifiOnlyContext } from "./wifiOnlyRule";

import { parityCases } from "@tentacle-tv/core/parity";

const NETWORKS: NetworkType[] = ["wifi", "cellular", "none", "other", "unknown"];
const PREFER_INPUTS: Array<{ name: string; input: { defaultNetwork: NetworkType | null; reported: NetworkType } }> = [];
for (const defaultNetwork of [null, ...NETWORKS]) for (const reported of NETWORKS) {
  PREFER_INPUTS.push({ name: `par défaut ${defaultNetwork}, rapporté ${reported}`, input: { defaultNetwork, reported } });
}

const ACTION_INPUTS: Array<{ name: string; input: WifiOnlyContext }> = [];
for (const wifiOnly of [false, true]) for (const networkType of NETWORKS) for (const cellularAck of [false, true]) {
  for (const reachable of [true, false, null, undefined]) {
    const input: WifiOnlyContext = { wifiOnly, networkType, cellularAck, reachable };
    if (reachable === undefined) delete (input as Partial<WifiOnlyContext>).reachable;
    ACTION_INPUTS.push({ name: `Wi-Fi seulement ${wifiOnly}, ${networkType}, accord ${cellularAck}, serveur ${String(reachable)}`, input });
  }
}

describe("« Wi-Fi seulement » — parité", () => {
  parityCases("offline/connectivity.preferNetwork.cases.json", PREFER_INPUTS, (input) => preferDefaultNetwork(input.defaultNetwork, input.reported));
  parityCases("offline/connectivity.wifiOnly.cases.json", ACTION_INPUTS, wifiOnlyAction);
});
