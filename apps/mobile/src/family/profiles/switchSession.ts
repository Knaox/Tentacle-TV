import {
  MOBILE_PROFILE_STAY_KEY,
  pickerStayOf,
  writeMobileStay,
  type KeyValueStore,
  type PickedProfileDto,
} from "@tentacle-tv/shared";
import { accountUserId, readActiveProfile } from "./profileSessionCore";
import { writeLaunchChoice } from "./launchChoice";
import { clearProfilePickerRequest, requestProfilePicker } from "./pickerRequest";

/**
 * Les BASCULES de session du mobile — module sans React Native, testé sous vitest
 * (`switchSession.test.ts`). La session elle-même est au MOTEUR (`session/openProfile`,
 * `family/profileFallback`) : il écrit ses clés, l'app repart au nom du nouveau profil d'elle-même
 * (`session/appSession.ts`). Ici, ce que l'APPAREIL en retient : le dernier profil choisi, et la demande
 * de « Qui regarde ? ».
 */

/** Ce que le moteur fait de la session (`session/engineSession.ts`). */
export interface ProfileGestures {
  /** Vrai : la session a basculé ; faux : son propre profil, déjà ouvert ; `null` : pas pu. */
  open(picked: PickedProfileDto): Promise<boolean | null>;
  /** Retour au compte de l'appareil. Faux : hors d'un profil, ou réserve illisible. */
  back(): Promise<boolean>;
}

export interface SwitchDeps {
  storage: KeyValueStore;
  serverUrl: string;
  session: ProfileGestures;
}

export type SwitchResult = "stay" | "switched" | "failed";

/** Ce que la case de « Qui regarde ? » à l'ouverture fixe : `stay` cochée, `ask` décochée. */
export type LaunchChoice = "ask" | "stay";

/**
 * Le profil choisi devient le DERNIER choisi de l'appareil ; `launch` — la
 * case « Ne plus proposer au démarrage » de « Qui regarde ? » à l'ouverture —
 * fixe aussi le choix de l'appareil (`stay` cochée, `ask` décochée). Sans
 * elle (« Changer de profil »), le choix reste : case cochée hier, c'est le
 * nouveau profil qui s'ouvrira au prochain démarrage.
 */
function rememberChoice(deps: SwitchDeps, accountId: string | null, picked: PickedProfileDto, launch: LaunchChoice | undefined): void {
  if (!accountId) return;
  if (launch) writeLaunchChoice(deps, launch);
  deps.storage.setItem(
    MOBILE_PROFILE_STAY_KEY,
    writeMobileStay(deps.storage.getItem(MOBILE_PROFILE_STAY_KEY), deps.serverUrl, accountId, pickerStayOf(picked.profile)),
  );
}

/**
 * Ce qui suit la réponse du serveur : son propre profil depuis la session
 * personnelle → rien ne bascule (`stay`) ; son profil depuis celle d'un
 * autre → la session personnelle reprend ; un autre profil → son jeton
 * devient celui de l'app.
 */
export async function commitMobilePick(picked: PickedProfileDto, deps: SwitchDeps, launch?: LaunchChoice): Promise<SwitchResult> {
  // Le choix se retient au nom du COMPTE de l'appareil, lu avant la bascule.
  const accountId = accountUserId(deps.storage);
  clearProfilePickerRequest();
  const switched = await deps.session.open(picked);
  if (switched === null) return "failed";
  rememberChoice(deps, accountId, picked, launch);
  return switched ? "switched" : "stay";
}

/** Oublie le profil retenu (« Changer de profil » : le prochain choix le remplace). */
export function forgetMobileStay(deps: Pick<SwitchDeps, "storage" | "serverUrl">): void {
  const accountId = accountUserId(deps.storage);
  if (!accountId) return;
  deps.storage.setItem(MOBILE_PROFILE_STAY_KEY, writeMobileStay(deps.storage.getItem(MOBILE_PROFILE_STAY_KEY), deps.serverUrl, accountId, null));
}

/**
 * Mettre fin à la session de PROFIL : retour EN COULISSE à la session personnelle, puis « Qui
 * regarde ? » exigé — jamais le compte sans son code, jamais une déconnexion. Exigé AVANT la
 * bascule : l'accueil du compte ne paraît pas entre les deux. Faux hors d'une session de profil
 * (l'appelant fait comme avant).
 */
export async function endMobileProfileSession(deps: Pick<SwitchDeps, "storage" | "session">, reason: string): Promise<boolean> {
  if (!readActiveProfile(deps.storage)) return false;
  requestProfilePicker(reason);
  if (await deps.session.back()) return true;
  clearProfilePickerRequest();
  return false;
}

/**
 * Plus de connexion pendant une session de profil : l'appareil revient au
 * compte qui s'y est connecté — le hors ligne est le sien, et aucun code PIN ne
 * se vérifie sans serveur (`offline-core` › `offlineSessionFallback`). Sans
 * « Qui regarde ? » exigé : au retour du réseau, rien ne se rouvre au nom d'un
 * profil. Rend le nom du compte revenu (`""` s'il est illisible), ou null si
 * rien n'a basculé (hors profil, réserve illisible : on ne touche à rien).
 */
export async function returnToAccountOffline(deps: Pick<SwitchDeps, "storage" | "session">): Promise<string | null> {
  if (!readActiveProfile(deps.storage)) return null;
  if (!(await deps.session.back())) return null;
  clearProfilePickerRequest();
  return storedUserName(deps.storage.getItem("tentacle_user"));
}

function storedUserName(raw: string | null): string {
  try {
    const name = raw ? (JSON.parse(raw) as { Name?: unknown }).Name : null;
    return typeof name === "string" ? name : "";
  } catch {
    return "";
  }
}
