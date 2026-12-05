/**
 * Octave — les FOURNISSEURS de suggestions : les extensions qui déclarent `music.recommend` dans leur manifeste
 * (`musicSuggestions.ts`, contribution générique — aucune n'est nommée ici). Le cœur les appelle LUI-MÊME, au nom
 * du compte, sur la socket de leur invité (comme la navigation, `navigationFetch.ts`) : un POST JSON, un corps
 * borné, un délai court. Une extension éteinte, pas configurée, refusée au compte ou muette : aucun titre d'elle,
 * sans erreur.
 */

import { randomUUID } from "crypto";
import { existsSync, readFileSync } from "fs";
import { request as httpRequest } from "http";
import { resolve } from "path";
import type { JellyfinUser } from "../../middleware/auth";
import { mayUseIsolatedPlugin } from "../../plugins/runtime/accountRights";
import { guestRequestHeaders, relaySessionOf, type RelayCaller } from "../../plugins/runtime/relay/relayHeaders";
import { isIsolatedPlugin, relayLookup, serverLocale } from "../../plugins/runtime/runtimeRegistry";
import { readPluginMusicManifest } from "../../routes/pluginMusicMeta";
import { DATA_DIR } from "../../services/pluginManager";
import { usablePlugins } from "../../services/pluginStorage/gate";

export interface SuggestionProvider {
  pluginId: string;
  /** Le chemin de base déclaré (`music.recommend`). */
  path: string;
}

const MANIFEST_TTL_MS = 30_000;
const MAX_BODY_BYTES = 2 * 1024 * 1024;
let declared: { at: number; providers: SuggestionProvider[] } | null = null;
let providersForTests: SuggestionProvider[] | null = null;

function recommendPathOf(pluginId: string): string | null {
  const manifestPath = resolve(DATA_DIR, pluginId, "plugin.json");
  if (!existsSync(manifestPath)) return null;
  try {
    return readPluginMusicManifest((JSON.parse(readFileSync(manifestPath, "utf-8")) as { music?: unknown }).music)?.recommend ?? null;
  } catch {
    return null;
  }
}

/** Les extensions actives, configurées et isolées qui déclarent la contribution (relu au plus toutes les 30 s). */
export function declaredProviders(now: number = Date.now()): SuggestionProvider[] {
  if (providersForTests) return providersForTests;
  if (declared && now - declared.at < MANIFEST_TTL_MS) return declared.providers;
  const providers: SuggestionProvider[] = [];
  for (const plugin of usablePlugins()) {
    if ((plugin.config as Record<string, unknown> | undefined)?.enabled !== true || !isIsolatedPlugin(plugin.pluginId)) continue;
    const path = recommendPathOf(plugin.pluginId);
    if (path) providers.push({ pluginId: plugin.pluginId, path });
  }
  declared = { at: now, providers };
  return providers;
}

/** Les fournisseurs que CE compte peut employer (les droits que l'extension tient déjà : `users.rights` → `canUse`). */
export async function providersFor(user: Pick<JellyfinUser, "userId" | "isAdmin" | "session">): Promise<SuggestionProvider[]> {
  const out: SuggestionProvider[] = [];
  for (const provider of declaredProviders()) {
    if (providersForTests || (await mayUseIsolatedPlugin(provider.pluginId, user))) out.push(provider);
  }
  return out;
}

export function callerOf(user: JellyfinUser): RelayCaller {
  return { userId: user.userId, userName: user.username, isAdmin: user.isAdmin, session: relaySessionOf(user.session) };
}

export type GuestPost = (provider: SuggestionProvider, subPath: string, caller: RelayCaller, body: unknown, timeoutMs: number) => Promise<unknown | null>;

/** Un POST JSON à l'invité, au nom du compte ; `null` : pas prêt, délai dépassé, refus, corps trop gros ou illisible. */
export const postToGuest: GuestPost = async (provider, subPath, caller, body, timeoutMs) => {
  const socket = (await relayLookup(provider.pluginId)?.ready()) ?? null;
  if (!socket) return null;
  const payload = Buffer.from(JSON.stringify(body), "utf8");
  const headers = guestRequestHeaders(
    { accept: "application/json", "content-type": "application/json", "content-length": String(payload.length) },
    caller,
    serverLocale(),
    randomUUID(),
  );
  return new Promise<unknown | null>((done) => {
    const req = httpRequest({ socketPath: socket, method: "POST", path: `${provider.path}${subPath}`, headers }, (res) => {
      if ((res.statusCode ?? 500) !== 200) {
        res.resume();
        done(null);
        return;
      }
      const chunks: Buffer[] = [];
      let size = 0;
      res.on("data", (chunk: Buffer) => {
        size += chunk.length;
        if (size > MAX_BODY_BYTES) {
          req.destroy();
          done(null);
          return;
        }
        chunks.push(chunk);
      });
      res.on("end", () => {
        try {
          done(JSON.parse(Buffer.concat(chunks).toString("utf8")));
        } catch {
          done(null);
        }
      });
      res.on("error", () => done(null));
    });
    req.setTimeout(timeoutMs, () => req.destroy());
    req.on("error", () => done(null));
    req.end(payload);
  });
};

/** Une extension est apparue, a été réglée ou coupée : la liste se relit à la prochaine demande. */
export function forgetSuggestionProviders(): void {
  declared = null;
}

/** Les tests : ces fournisseurs, sans manifeste ni droits (`null` : la vraie lecture). */
export function setSuggestionProvidersForTests(providers: SuggestionProvider[] | null): void {
  providersForTests = providers;
  declared = null;
}
