import type { useRouter } from "expo-router";

/** La page d'une extension, par sa route (`/discover?media=movie:603`) : chemin et requête séparés. */
export function openExtensionPage(router: ReturnType<typeof useRouter>, pluginId: string, href: string): void {
  const at = href.indexOf("?");
  const path = at < 0 ? href : href.slice(0, at);
  const query = at < 0 ? undefined : href.slice(at);
  router.push({ pathname: "/plugin/[pluginId]", params: { pluginId, path, ...(query ? { query } : {}) } });
}
