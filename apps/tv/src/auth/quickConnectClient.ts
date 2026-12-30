import { NativeModules } from "react-native";
import type { QueryClient } from "@tanstack/react-query";
import { appConfigQuery, quickConnectEntryShown } from "@tentacle-tv/api-client";
import { resolveServerCapabilities, trimTrailingSlashes } from "@tentacle-tv/shared";
import type { Pause, QuickConnectSecret } from "@tentacle-tv/tv-core";

/**
 * Ce que la connexion rapide (tv-core `session/quickConnect`) demande à l'appareil : un secret, une attente qu'on peut
 * lâcher, et ce que le serveur annonce de lui.
 */

interface SecretModule {
  draw?: () => QuickConnectSecret | null | undefined;
}

/** 32 octets du générateur du système et leur empreinte (`TentacleSecret`, natif) ; `null` : pas de connexion rapide. */
export function drawSecret(): QuickConnectSecret | null {
  const drawn = (NativeModules.TentacleSecret as SecretModule | undefined)?.draw?.();
  return drawn?.secret && drawn.verifier ? drawn : null;
}

/** Une tentative : tant qu'elle vit, elle attend et parle à l'écran ; arrêtée, elle ne fait plus rien. */
export interface Attempt {
  live: () => boolean;
  pause: Pause;
  stop: () => void;
}

export function openAttempt(): Attempt {
  let alive = true;
  let wake: (() => void) | null = null;
  return {
    live: () => alive,
    pause: (seconds) => {
      if (!alive) return Promise.resolve(false);
      return new Promise((resolve) => {
        const timer = setTimeout(() => { wake = null; resolve(alive); }, seconds * 1000);
        wake = () => { clearTimeout(timer); resolve(false); };
      });
    },
    stop: () => {
      alive = false;
      wake?.();
      wake = null;
    },
  };
}

/**
 * Le serveur choisi fait-il la connexion rapide ? Sa capacité (`account.quickConnect`) et le réglage de l'administration,
 * lus dans la requête de `useServerCapability` (même clé, même cache) — demandée ICI et non par le crochet : à l'accueil
 * du jumelage, il n'y a encore aucun serveur à qui poser la question.
 */
export async function quickConnectOffered(queryClient: QueryClient): Promise<boolean> {
  const config = await queryClient.fetchQuery(appConfigQuery()).catch(() => undefined);
  return quickConnectEntryShown({
    capable: resolveServerCapabilities(config).has("account.quickConnect"),
    features: config?.features?.quickConnect,
    profileSession: false,
  });
}

const PROBE_TIMEOUT_MS = 4_000;

/** Le `serverId` qu'annonce le serveur à cette adresse ; `null` : personne, ou pas un serveur Tentacle. */
export async function serverIdAt(address: string): Promise<string | null> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), PROBE_TIMEOUT_MS);
  try {
    const res = await fetch(`${trimTrailingSlashes(address)}/api/config`, { credentials: "omit", signal: controller.signal });
    const { serverId } = (await res.json()) as { serverId?: unknown };
    return typeof serverId === "string" ? serverId : null;
  } catch {
    return null;
  } finally {
    clearTimeout(timer);
  }
}
