/**
 * LES PAGES D'EXTENSION QUE L'APP DESSINE : celles que le moteur dit servies par une vue, pour ce compte et ce serveur. Un
 * serveur sans la capacité, une extension sans vue : elles n'y sont pas, et la page d'avant s'ouvre (`PluginWebView`).
 */
import { useMemo } from "react";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { ViewPage } from "../types";
import { useViewLanguage } from "../view/client";

export interface NativePages {
  pages: readonly ViewPage[];
  /** Le moteur a répondu : une page qui n'y est pas n'est pas à nous. */
  settled: boolean;
}

const NONE: readonly ViewPage[] = [];

export function useNativePages(): NativePages {
  const served = useCoreFeature("extensions.views");
  const lang = useViewLanguage();
  const fresh = useCoreQuery(served ? { domain: "extensions", type: "viewPages", lang, platform: "mobile" } : null);
  // Au lancement : celles que l'appareil a gardées, le temps que le serveur réponde.
  const kept = useCoreQuery(served && !fresh.data ? { domain: "extensions", type: "viewPagesKept", lang, platform: "mobile" } : null);
  const pages = served ? fresh.data ?? kept.data?.pages ?? NONE : NONE;
  const settled = !served || fresh.data !== undefined || (kept.data ?? null) !== null || fresh.status === "refused";
  return useMemo(() => ({ pages: pages.filter(({ admin }) => !admin), settled }), [pages, settled]);
}

export const nativePageOf = (pages: readonly ViewPage[], pluginId: string, nav: string | null): ViewPage | undefined =>
  pages.find((page) => page.pluginId === pluginId && (nav === null || page.nav === nav));
