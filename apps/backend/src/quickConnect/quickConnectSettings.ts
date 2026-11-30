import crypto from "crypto";
import { getConfigValue, getJellyfinUrl, getPublicUrl, setConfigValue } from "../services/configStore";
import { ensureInstallId } from "../services/jellyfinIdentity";
import { readRemoteAccessSettings } from "../remoteAccess/remoteAccessSettings";
import { isCapabilityDeclared } from "../serverCapabilities/declaredCapabilities";
import type { QuickConnectFeatures } from "./quickConnectContract";

/**
 * Ce que le serveur DIT de lui pour la connexion rapide : son identité
 * publique (`serverId`, `serverName`), ce que l'administration a laissé
 * allumé (`features.quickConnect`) et les adresses qu'il se reconnaît.
 *
 * Une capacité dit ce que le code sait faire ; ces réglages disent ce qui est
 * permis (`declaredCapabilities.ts`). Tout est allumé d'office.
 */

const KEYS = {
  enabled: "quick_connect_enabled",
  account: "quick_connect_account",
  relay: "quick_connect_relay",
} as const;

const on = (key: string): boolean => getConfigValue(key) !== "off";

/** Les choix de l'administration, tels qu'enregistrés. */
export function quickConnectSettings(): QuickConnectFeatures {
  return { enabled: on(KEYS.enabled), account: on(KEYS.account), relay: on(KEYS.relay) };
}

export async function saveQuickConnectSettings(next: Partial<QuickConnectFeatures>): Promise<QuickConnectFeatures> {
  for (const name of ["enabled", "account", "relay"] as const) {
    const value = next[name];
    if (typeof value === "boolean") await setConfigValue(KEYS[name], value ? "on" : "off");
  }
  return quickConnectSettings();
}

// Quick Connect de JELLYFIN : sans lui, aucune session de compte ne se frappe.
// Dernier état connu, relu au plus toutes les trente secondes, sans jamais retenir une réponse.
const PROBE_EVERY_MS = 30_000;
let jellyfinQuickConnect = true;
let probedAt = 0;

async function probeJellyfinQuickConnect(): Promise<void> {
  const base = getJellyfinUrl();
  if (!base) return;
  try {
    const res = await fetch(`${base}/QuickConnect/Enabled`, { signal: AbortSignal.timeout(3_000) });
    if (res.ok) jellyfinQuickConnect = (await res.json()) === true;
  } catch {
    /* Jellyfin muet : on garde le dernier état connu */
  }
}

export function noteJellyfinQuickConnect(enabled: boolean): void {
  jellyfinQuickConnect = enabled;
  probedAt = Date.now();
}

/** `GET /api/config` → `features.quickConnect` : ce qu'un client a le droit de proposer. */
export function quickConnectFeatures(now: number = Date.now()): QuickConnectFeatures {
  if (now - probedAt > PROBE_EVERY_MS) {
    probedAt = now;
    void probeJellyfinQuickConnect();
  }
  const settings = quickConnectSettings();
  const enabled = settings.enabled && isCapabilityDeclared("account.quickConnect");
  return { enabled, account: enabled && settings.account && jellyfinQuickConnect, relay: enabled && settings.relay };
}

export interface ServerIdentity {
  serverId: string;
  serverName: string;
}

let cachedServerId: string | null = null;

/** L'identifiant PUBLIC du serveur : dérivé de l'identifiant d'installation, jamais lui. */
export async function serverIdentity(): Promise<ServerIdentity> {
  cachedServerId ??= crypto.createHash("sha256").update(`tentacle-server-id\u0000${await ensureInstallId()}`).digest("hex").slice(0, 32);
  return { serverId: cachedServerId, serverName: getConfigValue("server_name")?.trim() || "Tentacle" };
}

export function resetServerIdentityForTests(): void {
  cachedServerId = null;
  jellyfinQuickConnect = true;
  probedAt = 0;
}

function origin(url: string | null | undefined): string | null {
  if (!url) return null;
  try {
    const parsed = new URL(url);
    return parsed.protocol === "http:" || parsed.protocol === "https:" ? parsed.origin : null;
  } catch {
    return null;
  }
}

/**
 * Les adresses que ce serveur se reconnaît : son lien public, puis — pour un
 * appareil de la MAISON seulement — son adresse locale réglée et celle par
 * laquelle on vient de le joindre. Jamais le plan du domicile à un appareil
 * d'ailleurs (`pairingAddress.ts`).
 */
export function knownServerAddresses(options: { home: boolean; reachedAt?: string | null }): string[] {
  const addresses = [origin(getPublicUrl())];
  if (options.home) addresses.push(origin(readRemoteAccessSettings().localUrl), origin(options.reachedAt));
  return [...new Set(addresses.filter((address): address is string => address !== null))];
}
