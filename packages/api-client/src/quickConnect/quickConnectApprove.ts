/**
 * LA CONNEXION RAPIDE — valider un appareil depuis celui-ci (S1205, mobile d'abord) : les trois routes du contrat
 * (`QUICK_CONNECT_PATHS.lookup`, `approve`, `deny` — tout en `POST`, corps JSON, rien de secret dans une adresse) et
 * les ÉTAPES du geste, pures (l'écran tient l'étape en état, les essais les jouent sans React) :
 *
 *   code lu ou tapé → `lookupStep` → « Connecter cet appareil ? » (ce que `lookup` rend)
 *                   → `decideStep(…, true)` → connecté · `decideStep(…, false)` → refusé
 *
 * Seule une session PERSONNELLE valide : le serveur le tient (`personal_session_required`), l'écran ne montre même pas
 * l'entrée à une session de profil (`quickConnectEntryShown`).
 */

import {
  QUICK_CONNECT_PATHS,
  QUICK_CONNECT_REFUSALS,
  type QuickConnectApproveReply,
  type QuickConnectFeatures,
  type QuickConnectLookupReply,
  type QuickConnectRefusalCode,
  type QuickConnectTarget,
  trimTrailingSlashes,
} from "@tentacle-tv/shared";
import { tentacleApiFetch, TentacleApiError } from "../hooks/usePreferences";

export interface QuickConnectApproveApi {
  lookup: (body: { code: string; key?: string }) => Promise<QuickConnectLookupReply>;
  approve: (requestId: string) => Promise<QuickConnectApproveReply>;
  deny: (requestId: string) => Promise<unknown>;
}

const post = (body: unknown): RequestInit => ({ method: "POST", body: JSON.stringify(body) });

export const quickConnectApproveApi: QuickConnectApproveApi = {
  lookup: (body) => tentacleApiFetch<QuickConnectLookupReply>(QUICK_CONNECT_PATHS.lookup, post(body)),
  approve: (requestId) => tentacleApiFetch<QuickConnectApproveReply>(QUICK_CONNECT_PATHS.approve, post({ requestId })),
  deny: (requestId) => tentacleApiFetch<unknown>(QUICK_CONNECT_PATHS.deny, post({ requestId })),
};

/**
 * Pourquoi ça n'a pas abouti : un refus du contrat (`quickConnect:refusals.<code>`), `server_error` pour tout le
 * reste (réseau, réponse illisible, refus d'accès du compte), `other_server` pour un QR d'un autre serveur.
 */
export type QuickConnectApprovalRefusal = QuickConnectRefusalCode | "server_error" | "other_server";

const KNOWN = new Set<string>(QUICK_CONNECT_REFUSALS);

export function quickConnectRefusalOf(error: unknown): QuickConnectApprovalRefusal {
  if (!(error instanceof TentacleApiError)) return "server_error";
  try {
    const code = (JSON.parse(error.message) as { error?: unknown }).error;
    return typeof code === "string" && KNOWN.has(code) ? (code as QuickConnectRefusalCode) : "server_error";
  } catch {
    return "server_error";
  }
}

export type QuickConnectApprovalStep =
  | { kind: "idle" }
  | { kind: "looking"; target: QuickConnectTarget }
  | { kind: "confirm"; target: QuickConnectTarget; lookup: QuickConnectLookupReply }
  | { kind: "deciding"; target: QuickConnectTarget; lookup: QuickConnectLookupReply; approving: boolean }
  | { kind: "approved"; deviceName: string }
  | { kind: "denied" }
  | { kind: "refused"; refusal: QuickConnectApprovalRefusal };

const sameServer = (a: string, b: string) => trimTrailingSlashes(a).toLowerCase() === trimTrailingSlashes(b).toLowerCase();

/**
 * Ce que le serveur sait du code. `ownServerUrl` : l'adresse de notre serveur — un QR qui en nomme un autre et dont
 * le code est inconnu ici le dit (« ce QR code vient d'un autre serveur ») plutôt qu'un « code inconnu ».
 */
export async function lookupStep(api: QuickConnectApproveApi, target: QuickConnectTarget, ownServerUrl: string | null): Promise<QuickConnectApprovalStep> {
  try {
    const lookup = await api.lookup({ code: target.code.code, ...(target.key ? { key: target.key } : {}) });
    return { kind: "confirm", target, lookup };
  } catch (error) {
    const refusal = quickConnectRefusalOf(error);
    const elsewhere = refusal === "unknown_code" && target.serverUrl !== null && ownServerUrl !== null && !sameServer(target.serverUrl, ownServerUrl);
    return { kind: "refused", refusal: elsewhere ? "other_server" : refusal };
  }
}

/** « Connecter » (`approving`) ou « Ce n'est pas moi ». */
export async function decideStep(api: QuickConnectApproveApi, lookup: QuickConnectLookupReply, approving: boolean): Promise<QuickConnectApprovalStep> {
  try {
    if (!approving) {
      await api.deny(lookup.requestId);
      return { kind: "denied" };
    }
    const reply = await api.approve(lookup.requestId);
    return { kind: "approved", deviceName: reply.deviceName || lookup.deviceName };
  } catch (error) {
    return { kind: "refused", refusal: quickConnectRefusalOf(error) };
  }
}

/**
 * L'entrée « Connexion rapide » : le serveur déclare `account.quickConnect`, l'administration ne l'a pas coupée
 * (`features.quickConnect.enabled`, absent = allumé), et la session est PERSONNELLE (jamais un profil de la Famille).
 */
export function quickConnectEntryShown(input: { capable: boolean; features: QuickConnectFeatures | undefined; profileSession: boolean }): boolean {
  return input.capable && input.features?.enabled !== false && !input.profileSession;
}
