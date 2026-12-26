/**
 * Les questions de l'entrée au moteur — sans une ligne de règle : ce qu'est une adresse, quels serveurs proposer,
 * quels comptes un Jellyfin montre, et ouvrir la session en direct. Chaque refus est un code d'une liste fermée.
 */
import type { ConnectIdentified } from "@tentacle-tv/core/generated/ConnectIdentified";
import type { ConnectPublicUser } from "@tentacle-tv/core/generated/ConnectPublicUser";
import type { ConnectServer } from "@tentacle-tv/core/generated/ConnectServer";
import { askSession } from "@/session/engineSession";
import { EngineRefusal } from "../signInFailure";
import { setJellyfinTarget, type JellyfinTarget } from "./jellyfinTarget";

/** Deux serveurs essayés de front, HTTPS puis HTTP, chacun borné : plus long que le délai ordinaire de la porte. */
const IDENTIFY_TIMEOUT_MS = 60_000;
/** Ce qu'un écran d'entrée propose sous le champ. */
const MAX_OFFERED = 5;

/** Serveur Tentacle, Jellyfin, ou ni l'un ni l'autre — et pourquoi. Rejette sur une saisie qui n'est pas une adresse. */
export async function identifyAddress(address: string): Promise<ConnectIdentified> {
  const answer = await askSession({ domain: "connect", type: "identify", address }, IDENTIFY_TIMEOUT_MS);
  if (!answer.ok) throw new EngineRefusal(answer.code);
  return answer.data;
}

/** La connexion directe à un Jellyfin existe-t-elle dans cette app ? (Compilée ou non : le moteur le dit.) */
export async function directOffered(): Promise<boolean> {
  const answer = await askSession({ domain: "connect", type: "entry" });
  return answer.ok && answer.data.directOffered;
}

/**
 * Les Jellyfin connus de l'appareil, puis ceux que le réseau local annonce. La recherche se tait là où le système ne
 * la permet pas (iOS, sans le droit d'Apple) : les connus seuls, et l'adresse se tape.
 */
export async function offeredServers(): Promise<ConnectServer[]> {
  const answer = await askSession({ domain: "connect", type: "discover", listenMs: null });
  return answer.ok ? answer.data.servers.slice(0, MAX_OFFERED) : [];
}

/** Les comptes que ce Jellyfin montre sur son écran de connexion ; souvent aucun. */
export async function shownAccounts(baseUrl: string): Promise<ConnectPublicUser[]> {
  const answer = await askSession({ domain: "connect", type: "publicUsers", baseUrl });
  return answer.ok ? answer.data : [];
}

/** Ouvre la session en direct, au nom de ce compte ; l'appareil le retient. Un mot de passe vide est permis. */
export async function signInToJellyfin(target: JellyfinTarget, username: string, password: string): Promise<void> {
  const answer = await askSession({ domain: "session", type: "loginDirect", baseUrl: target.baseUrl, username, password });
  if (!answer.ok) throw new EngineRefusal(answer.code);
  await rememberJellyfin(target);
}

/** La session vient de s'ouvrir chez ce Jellyfin : l'appareil le retient, avec ce compte. */
export function rememberJellyfin(target: JellyfinTarget) {
  return askSession({ domain: "accounts", type: "directRemember", serverName: target.name, serverVersion: target.version });
}

/**
 * Personne n'est connecté : à la connexion de quel serveur ramener ? Celle qu'on vient de quitter. Un Jellyfin en
 * direct devient le but de l'écran de connexion ; un serveur Tentacle l'est déjà par son adresse gardée.
 */
export async function restoreEntry(): Promise<void> {
  const answer = await askSession({ domain: "connect", type: "entry" });
  if (!answer.ok) return;
  const { start } = answer.data;
  if (start.kind !== "direct") return;
  const known = (await offeredServers()).find((server) => server.address === start.serverUrl);
  setJellyfinTarget({ baseUrl: start.serverUrl, name: known?.name ?? null, version: known?.version ?? null });
}
