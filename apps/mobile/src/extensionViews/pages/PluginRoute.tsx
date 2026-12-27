/**
 * `/plugin/<extension>?path=…&query=…` : une page d'extension empilée, ouverte par un lien ou une notification. Dessinée par
 * l'app quand l'extension la sert en vue ; sinon sa page d'avant, en WebView, inchangée.
 */
import { useMemo } from "react";
import { View } from "react-native";
import { useLocalSearchParams } from "expo-router";
import { PluginWebViewScreen } from "@/screens/PluginWebViewScreen";
import { BesideColumn } from "@/kit/shell/BesideColumn";
import { useTheme } from "@/theme";
import { readHref } from "../act/address";
import type { ViewAddress } from "../types";
import { ExtensionPage } from "./ExtensionPage";
import { nativePageOf, useNativePages } from "./useNativePages";

/** La page d'avant se pose à côté de la colonne, et compte avec la barre, comme elle l'a toujours fait. */
const ALONGSIDE = {} as const;

export function PluginRoute() {
  const { pluginId = "", path, query } = useLocalSearchParams<{ pluginId: string; path?: string; query?: string }>();
  const theme = useTheme();
  const { pages, settled } = useNativePages();
  const page = nativePageOf(pages, pluginId, path ?? null);
  const view = page?.view;
  const address = useMemo<ViewAddress | null>(() => (view ? { pluginId, path: view, state: readHref(query ?? "").state } : null), [pluginId, view, query]);
  if (page && address) return <ExtensionPage address={address} title={page.label} chrome="stacked" />;
  // Le moteur n'a pas encore répondu : rien, plutôt qu'une WebView qui disparaîtrait.
  if (!settled) return <View style={{ flex: 1, backgroundColor: theme.colors.surface.s0 }} />;
  return <BesideColumn options={ALONGSIDE} root={false}><PluginWebViewScreen /></BesideColumn>;
}
