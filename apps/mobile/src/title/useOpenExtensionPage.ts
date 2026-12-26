import { useCallback } from "react";
import { useRouter } from "expo-router";
import { useTitleProvider } from "@/components/external/useExternalTitle";
import { useOpenPluginHref } from "@/components/external/useOpenPluginHref";

/** Ouvre la page qu'une extension désigne (« choisir les saisons » chez elle). Les pages natives des extensions la remplaceront (vague 3). */
export function useOpenExtensionPage(): (href: string) => void {
  const { provider } = useTitleProvider();
  const push = useOpenPluginHref(provider);
  const router = useRouter();
  return useCallback((href: string) => { if (provider) push(href); else router.push("/"); }, [provider, push, router]);
}
