import { useCallback } from "react";
import { useRouter } from "expo-router";
import type { TitleProvider } from "@tentacle-tv/shared";
import { openExtensionLink } from "@/extensionViews/pages/openExtension";

/** Ouvre une page de l'extension par sa route (`/recettes?plat=7`). Sans extension, rien. */
export function useOpenPluginHref(provider: TitleProvider | null): (href: string) => void {
  const router = useRouter();
  return useCallback((href: string) => { if (provider) openExtensionLink(router, provider.pluginId, href); }, [provider, router]);
}
