import { useEffect } from "react";
import { BackHandler } from "react-native";
import { usePathname, useRouter, useSegments } from "expo-router";
import { backGoesHome } from "./backGoesHome";

/** Voir `backGoesHome`. Le retour du système n'existe que sur Android : ailleurs, rien ne l'appelle. */
export function AloneBack(): null {
  const router = useRouter();
  const pathname = usePathname();
  const group: string | undefined = useSegments()[0];
  useEffect(() => {
    const held = BackHandler.addEventListener("hardwareBackPress", () => {
      if (!backGoesHome({ canGoBack: router.canGoBack(), group, pathname })) return false;
      router.replace("/");
      return true;
    });
    return () => held.remove();
  }, [router, group, pathname]);
  return null;
}
