import { useCallback } from "react";
import { useRouter } from "expo-router";
import { useTitleSource } from "@/components/external/useExternalTitle";
import { openExtensionLink } from "@/extensionViews/pages/openExtension";

/** Ouvre la page qu'une extension désigne (« choisir les saisons » chez elle). */
export function useOpenExtensionPage(): (href: string) => void {
  const source = useTitleSource();
  const router = useRouter();
  return useCallback((href: string) => { if (source) openExtensionLink(router, source, href); else router.push("/"); }, [source, router]);
}
