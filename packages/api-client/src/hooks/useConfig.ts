import { useQuery } from "@tanstack/react-query";
import type { FamilyCapability, QuickConnectFeatures } from "@tentacle-tv/shared";
import { functionHere, useFunctionHere } from "../core/functionHere";

let _backendBase = "";

export function setConfigBackendUrl(url: string) {
  _backendBase = url.replace(/\/$/, "");
}

export interface AppFeatures {
  downloads: boolean;
  demo: boolean;
  sharedWatchlists?: boolean;
  /** La Famille : absente d'un serveur d'avant (rien ne s'en montre alors). */
  family?: FamilyCapability;
  /** La connexion rapide : ce que l'administration laisse allumé (absent d'un serveur d'avant). */
  quickConnect?: QuickConnectFeatures;
}

export interface AppConfig {
  version: string;
  brandName: string;
  features: AppFeatures;
  /** Les capacités déclarées (`serverCapabilities.ts`). Absent d'un serveur d'avant 1.24.0 :
   *  ne se lit jamais directement — `useServerCapability`. */
  capabilities?: string[];
}

const defaultConfig: AppConfig = {
  version: "0.0.0",
  brandName: "Tentacle TV",
  features: { downloads: false, demo: false },
};

/** La requête `["app-config", serveur]` : `useAppConfig`, et la relecture
 *  forcée de la porte de la migration (`fetchQuery`, même clé, même cache). */
export function appConfigQuery() {
  return {
    // Par serveur : un changement de serveur ne garde pas les capacités de l'autre
    // (les invalidations sur `["app-config"]` couvrent toutes les entrées).
    // TRANSITION — session directe : pas de serveur à interroger. La configuration « d'un serveur qui ne
    // déclare rien », sans requête, sous une clé à part (l'adresse d'un serveur d'avant reste en mémoire).
    queryKey: ["app-config", functionHere("server.config") ? _backendBase : "direct"],
    queryFn: async (): Promise<AppConfig> => {
      if (!functionHere("server.config")) return defaultConfig;
      const res = await fetch(`${_backendBase}/api/config`);
      if (!res.ok) return defaultConfig;
      return res.json();
    },
    staleTime: 5 * 60_000, // refresh every 5 min
    retry: false,
  } as const;
}

export function useAppConfig() {
  // Suivie : la requête change de clé quand la session passe du serveur au direct, ou l'inverse.
  useFunctionHere("server.config");
  return useQuery(appConfigQuery());
}

export interface AutoplayConfig {
  /** Seuil (%) = MaxResumePct de Jellyfin : à ce % de lecture, l'épisode est « vu ». */
  maxResumePct: number;
}

const defaultAutoplayConfig: AutoplayConfig = { maxResumePct: 90 };

/**
 * Config du déclenchement auto-play, POLLÉE pendant une lecture active
 * (`active=true` → refetch 30 s ; le backend cache MaxResumePct 30 s → une
 * mise à jour dans Jellyfin s'applique en ≤ ~60 s, même en cours de lecture).
 */
export function useAutoplayConfig(active: boolean, options?: { enabled?: boolean }) {
  // TRANSITION — session directe : le seuil par défaut (celui de Jellyfin), sans serveur à qui le demander.
  const here = useFunctionHere("server.config");
  const enabled = here && (options?.enabled ?? true);
  return useQuery({
    queryKey: ["autoplay-config"],
    queryFn: async (): Promise<AutoplayConfig> => {
      const res = await fetch(`${_backendBase}/api/config/autoplay`);
      if (!res.ok) return defaultAutoplayConfig;
      return res.json();
    },
    enabled,
    staleTime: 15_000,
    refetchInterval: active && enabled ? 30_000 : false,
    retry: false,
  });
}
