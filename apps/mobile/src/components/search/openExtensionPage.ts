import type { useRouter } from "expo-router";
import type { Seed } from "@/extensionViews/act/seeds";
import { openExtensionLink } from "@/extensionViews/pages/openExtension";

/** La page d'une extension, par sa route (`/recettes?plat=7`) ; `seed` : ce que la carte touchée montre déjà. */
export function openExtensionPage(router: ReturnType<typeof useRouter>, pluginId: string, href: string, seed?: Seed): void {
  openExtensionLink(router, pluginId, href, seed);
}
