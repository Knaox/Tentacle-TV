/** `/plugin/view` : une vue d'extension empilée comme une page. */
import { useMemo } from "react";
import { useLocalSearchParams } from "expo-router";
import { readState } from "../act/address";
import { seedOf } from "../act/seeds";
import type { ViewAddress } from "../types";
import { ExtensionPage } from "./ExtensionPage";

export function ViewRoute() {
  const { plugin = "", path = "", state, key = "" } = useLocalSearchParams<Record<string, string>>();
  const address = useMemo<ViewAddress>(() => ({ pluginId: plugin, path, state: readState(state) }), [plugin, path, state]);
  return <ExtensionPage address={address} title={seedOf(key)?.title ?? ""} chrome="stacked" />;
}
