/**
 * Parité du réseau du téléphone avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/rules/connectivity/network_link.rs`) :
 * le type retenu, et la perte du lien.
 */
import { describe } from "vitest";
import { isLinkLost, mapNetworkType, type NetworkLinkState } from "./networkLink";

import { parityCases } from "@tentacle-tv/core/parity";

const TYPES: Array<string | undefined> = [undefined, "", "WIFI", "wifi", "Cellular", "CELLULAR", "NONE", "none", "UNKNOWN", "Unknown", "ETHERNET", "VPN", "bluetooth", "wiﬁ", " WIFI"];
const CONNECTED: Array<boolean | undefined> = [undefined, true, false];
const REACHABLE: Array<boolean | null | undefined> = [undefined, null, true, false];

const INPUTS: Array<{ name: string; input: NetworkLinkState }> = [];
for (const type of TYPES) for (const isConnected of CONNECTED) for (const isInternetReachable of REACHABLE) {
  const input: NetworkLinkState = {};
  if (type !== undefined) input.type = type;
  if (isConnected !== undefined) input.isConnected = isConnected;
  if (isInternetReachable !== undefined) input.isInternetReachable = isInternetReachable;
  INPUTS.push({ name: JSON.stringify(input), input });
}

describe("réseau du téléphone — parité", () => {
  parityCases("offline/connectivity.networkLink.cases.json", INPUTS, (input) => ({ type: mapNetworkType(input), lost: isLinkLost(input) }));
});
