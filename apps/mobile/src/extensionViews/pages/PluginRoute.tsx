/**
 * `/plugin/<extension>?path=…&query=…` : une page d'extension empilée, ouverte par un lien ou une notification. Dessinée par
 * l'app quand l'extension la sert en vue ; sinon sa page d'avant, en WebView, inchangée.
 */
import { useMemo } from "react";
import { useLocalSearchParams } from "expo-router";
import { PluginWebViewScreen } from "@/screens/PluginWebViewScreen";
import { BesideColumn } from "@/kit/shell/BesideColumn";
import { readHref } from "../act/address";
import type { ViewAddress } from "../types";
import { ExtensionPage } from "./ExtensionPage";
import { PagePending } from "./PagePending";
import { surfaceOf } from "./pageSurface";
import { useExtensionList } from "./useExtensionList";

/** La page d'avant se pose à côté de la colonne, et compte avec la barre, comme elle l'a toujours fait. */
const ALONGSIDE = {} as const;

export function PluginRoute() {
  const { pluginId = "", path, query } = useLocalSearchParams<{ pluginId: string; path?: string; query?: string }>();
  const surface = surfaceOf(useExtensionList(), pluginId, path ?? null);
  const page = surface.kind === "native" ? surface.page : null;
  const view = page?.view;
  const address = useMemo<ViewAddress | null>(() => (view ? { pluginId, path: view, state: readHref(query ?? "").state } : null), [pluginId, view, query]);
  if (page && address) return <ExtensionPage address={address} title={page.label} chrome="stacked" />;
  if (surface.kind !== "web") return <PagePending code={surface.kind === "trouble" ? surface.code : null} chrome="stacked" />;
  return <BesideColumn options={ALONGSIDE} root={false}><PluginWebViewScreen /></BesideColumn>;
}
