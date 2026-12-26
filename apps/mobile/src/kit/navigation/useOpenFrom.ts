/** Ouvrir un écran depuis une image désignée par son nom, sans qu'un doigt s'y soit posé (un bouton de la scène). */
import { useCallback } from "react";
import { useRouter, type Href } from "expo-router";
import { origins } from "./originRegistry";

export function useOpenFrom(): (originId: string, href: Href) => void {
  const router = useRouter();
  return useCallback((originId, href) => {
    origins.touchNamed(originId, Date.now());
    router.push(href);
  }, [router]);
}
