/**
 * Ce qui n'a pas marché à l'entrée, en mots de spectateur — jamais un code, jamais un message brut. Le moteur choisit les phrases
 * (`core/…/session/discovery/words.rs`) ; ici, on les dit dans la langue de l'app.
 */
import type { ConnectFailure } from "@tentacle-tv/core/generated/ConnectFailure";
import type { ConnectPlace } from "@tentacle-tv/core/generated/ConnectPlace";
import type { ConnectWords } from "@tentacle-tv/core/generated/ConnectWords";
import { recordProblem } from "@/problems/problemJournalStore";
import { askSession } from "@/session/engineSession";
import { EngineRefusal, SignInFailure } from "../signInFailure";

type Translate = (key: string, values?: Record<string, string | number>) => string;

const said = (words: readonly ConnectWords[], t: Translate): string => words.map(({ key, values }) => t(key, values)).filter(Boolean).join(" ");

/** Pourquoi l'adresse tapée n'a rien donné, et quoi faire. */
export const addressFailureText = (found: { words: readonly ConnectWords[] }, t: Translate): string => said(found.words, t);

function failureOf(error: unknown): ConnectFailure {
  if (error instanceof SignInFailure) return { status: error.status, refusal: error.refusal };
  return { code: error instanceof EngineRefusal ? error.code : null };
}

/**
 * Une connexion ou une inscription refusée : par le serveur, par Jellyfin en direct, ou par le moteur avant eux. Notée au journal
 * local quand c'est un problème du modèle commun. Sans moteur, rien n'a pu partir : le serveur est injoignable.
 */
export async function failureText(error: unknown, place: ConnectPlace, t: Translate): Promise<string> {
  const answer = await askSession({ domain: "connect", type: "failureWords", failure: failureOf(error), place });
  if (!answer.ok) return t("errors:reasonServerUnreachable");
  const { lines, problem } = answer.data;
  if (problem) recordProblem(problem);
  return said(lines, t);
}

/** L'hôte d'une adresse, sans son protocole : à QUI on donne son mot de passe. */
export function hostOf(url: string): string {
  return /^[a-z]+:\/\/([^/?#]+)/i.exec(url)?.[1] ?? url;
}
