import { validateCoreSession } from "@tentacle-tv/api-client";
import { DEVICE_ACCOUNTS_KEY } from "@tentacle-tv/tv-core";
import { askEngine } from "../core/askEngine";
import { directMarkOf } from "../core/directSession";
import { forgetDirectAccount } from "./directAccounts";
import { showProfiles } from "./profileSession";
import type { UnpairContext } from "./unpair";

/**
 * La fin d'une session SANS serveur Tentacle : la TV qu'on déjumelle, et le compte dont le jeton est mort. Aucune règle
 * ici : le moteur tient les comptes de l'appareil (`tentacle_device_accounts`) et leurs jetons (au coffre).
 */

/** Le temps laissé au moteur pour oublier les comptes : un Jellyfin muet ne retient pas le déjumelage. */
const FORGET_TIMEOUT_MS = 8_000;

/** Le moteur tient-il ici des comptes, ouverts ou non ? Ils partent au déjumelage, et avant un jumelage. */
export function holdsDirectAccounts(storage: UnpairContext["storage"]): boolean {
  return directMarkOf(storage) !== null || !!storage.getItem(DEVICE_ACCOUNTS_KEY);
}

/** AVANT la purge du stockage : le moteur vide le coffre, puis dit adieu à chaque Jellyfin — le jeton meurt chez lui. */
export async function forgetDirectAccounts(): Promise<void> {
  const forgetting = askEngine({ domain: "accounts", type: "directForgetAll" }, FORGET_TIMEOUT_MS).then(() => undefined, () => undefined);
  await Promise.race([forgetting, new Promise<void>((resolve) => setTimeout(resolve, FORGET_TIMEOUT_MS))]);
}

/**
 * La session du compte ouvert vit-elle encore ? Le moteur tranche chez SON Jellyfin (`/Users/Me`, deux refus avant de
 * conclure). Morte, CE compte est déconnecté — sa tuile reste, le rouvrir redemande de se connecter — et la TV revient à
 * « Qui regarde ? » ; les autres ne bougent pas. Tout autre verdict (panne, moteur absent) garde la session. `throttled` :
 * au retour au premier plan, une question par minute au plus.
 */
export async function endDirectSessionIfExpired(context: UnpairContext, { throttled = false } = {}): Promise<void> {
  const before = await askEngine({ domain: "accounts", type: "directState" });
  const open = before.ok ? before.data.picker.profiles.find((profile) => profile.current) : undefined;
  if ((await validateCoreSession(throttled)) !== "expired") return;
  if (open) await askEngine({ domain: "accounts", type: "directSignOut", account: open.account });
  forgetDirectAccount(context, open?.account.userId);
  showProfiles("switch");
}
