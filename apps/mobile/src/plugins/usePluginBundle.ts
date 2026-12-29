/**
 * LE CODE DES PAGES WEB d'extension (le repli : une extension sans vues, un serveur d'avant), lu par l'app et non par la page :
 * une WebView n'a pas d'origine, elle se le verrait refuser. Gardé tant que l'app est ouverte.
 */
import { useEffect } from "react";
import { queryOptions, useQuery, useQueryClient } from "@tanstack/react-query";
import { useExtensionList } from "@/extensionViews/pages/useExtensionList";
import { useServerUrl } from "@/providers/ServerUrlContext";
import { getAppSession } from "@/session/appSession";

async function codeOf(url: string): Promise<string> {
  const { token } = getAppSession();
  if (!token) throw new Error("Not authenticated");
  const res = await fetch(url, { headers: { Authorization: `Bearer ${token}` } });
  if (!res.ok) throw new Error(`Extension code fetch failed: ${res.status}`);
  return res.text();
}

/** React, React Query, i18next : ce que toutes les pages partagent. */
const sharedDeps = (serverUrl: string | null) => queryOptions({
  queryKey: ["shared-deps", serverUrl],
  queryFn: () => codeOf(`${serverUrl}/api/plugins/shared-deps.js`),
  enabled: !!serverUrl,
  staleTime: 60 * 60_000,
  gcTime: Infinity,
});

const bundle = (serverUrl: string | null, pluginId: string | undefined) => queryOptions({
  queryKey: ["plugin-bundle", pluginId, serverUrl],
  queryFn: () => codeOf(`${serverUrl}/api/plugins/${pluginId}/bundle`),
  enabled: !!pluginId && !!serverUrl,
  staleTime: 10 * 60_000,
});

export function useSharedDeps() {
  return useQuery(sharedDeps(useServerUrl().serverUrl));
}

export function usePluginBundle(pluginId: string | undefined) {
  return useQuery(bundle(useServerUrl().serverUrl, pluginId));
}

/**
 * Lu d'avance, pour que la page s'ouvre aussitôt : seulement celui des extensions que le moteur nomme. Une extension dont l'app
 * dessine les pages n'a pas à livrer le sien.
 */
export function usePrefetchPluginBundles(): void {
  const { list: { webCode } } = useExtensionList();
  const { serverUrl } = useServerUrl();
  const queryClient = useQueryClient();
  useEffect(() => {
    if (webCode.length === 0 || !serverUrl || !getAppSession().token) return;
    void queryClient.prefetchQuery(sharedDeps(serverUrl));
    for (const pluginId of webCode) void queryClient.prefetchQuery(bundle(serverUrl, pluginId));
  }, [webCode, serverUrl, queryClient]);
}
