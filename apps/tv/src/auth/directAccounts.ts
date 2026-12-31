import { flushPlaybackOutboxFor } from "@tentacle-tv/api-client";
import { PROFILE_STORAGE_KEYS, beginProfileLeave, endWipe, wipeAccount } from "@tentacle-tv/tv-core";
import { askEngine } from "../core/askEngine";
import { applyDirectSession } from "../core/directSession";
import { notifySessionChanged } from "./sessionEvents";
import { forgetSessionMemory, rereadSessionSettings } from "./sessionMemory";
import { sessionOwnerOf } from "./sessionOwner";
import type { UnpairContext } from "./unpair";

/**
 * Le compte Jellyfin ouvert SANS serveur Tentacle : l'app l'adopte, l'app le quitte. Le moteur ouvre et referme la session
 * (`session/*`, `accounts/direct*`, `family/whoPick` : jeton, compte et marque, écrits par lui dans le stockage) ; ici, ce
 * que l'app tient à côté — son client Jellyfin, ses caches, ses réglages. Aucune règle.
 */

/** Le temps laissé aux rapports de lecture pour partir avec le jeton du compte qu'on quitte. */
const OUTBOX_FLUSH_BUDGET_MS = 3_000;

/** Le compte qu'on vient de quitter : « Qui regarde ? » y pose le focus, comme sur une TV jumelée. En mémoire seulement. */
let lastLeft: string | null = null;
export const lastLeftDirectAccount = (): string | null => lastLeft;

/** Le moteur vient d'ouvrir un compte : l'app parle désormais à ce Jellyfin, en son nom, et à lui seul. */
export function adoptDirectAccount({ jfClient, storage, queryClient }: UnpairContext): void {
  forgetSessionMemory({ jfClient, queryClient });
  // L'adresse d'un serveur Tentacle quitté : ce qui la lit lui enverrait le jeton de ce compte Jellyfin.
  storage.removeItem("tentacle_server_url");
  applyDirectSession(jfClient, storage);
  rereadSessionSettings();
  notifySessionChanged();
}

/**
 * Le compte s'est refermé au moteur : rien de lui ne reste à l'app — la même purge qu'un profil quitté (Famille).
 * `userId` : le compte, quand le moteur en a déjà effacé la trace du stockage.
 */
export function forgetDirectAccount({ jfClient, storage, queryClient }: UnpairContext, userId: string | null = null): void {
  lastLeft = userId ?? lastLeft;
  beginProfileLeave(storage, null, Date.now());
  forgetSessionMemory({ jfClient, queryClient });
  wipeAccount(storage, PROFILE_STORAGE_KEYS);
  rereadSessionSettings();
  endWipe(storage);
  notifySessionChanged();
}

/** « Changer de profil » : le moteur referme le compte (son jeton reste au coffre), puis l'app l'oublie. */
export async function leaveDirectAccount(context: UnpairContext): Promise<void> {
  const owner = sessionOwnerOf(context.storage, context.jfClient.getDeviceId());
  if (owner) {
    const flush = flushPlaybackOutboxFor(context.jfClient, owner.userId).catch(() => undefined);
    await Promise.race([flush, new Promise((resolve) => setTimeout(resolve, OUTBOX_FLUSH_BUDGET_MS))]);
  }
  await askEngine({ domain: "accounts", type: "directLeave" });
  forgetDirectAccount(context, owner?.userId);
}

/**
 * Une connexion aboutie après qu'on y a renoncé : son jeton meurt chez Jellyfin. `known` : le compte avait déjà sa tuile
 * ici, elle reste (« Se reconnecter ») ; sinon la TV n'en garde rien.
 */
export async function dropUnwantedAccount(known: boolean): Promise<void> {
  const state = await askEngine({ domain: "accounts", type: "directState" });
  const open = state.ok ? state.data.picker.profiles.find((profile) => profile.current) : undefined;
  if (open) await askEngine({ domain: "accounts", type: known ? "directSignOut" : "directForget", account: open.account });
}
