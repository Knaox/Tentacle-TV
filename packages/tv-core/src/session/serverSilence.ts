/**
 * LE SERVEUR MUET : il accepte la connexion et ne répond jamais. Ni erreur, ni
 * réponse — la surveillance du serveur, qui ne sonde qu'après une erreur, ne
 * voyait rien, et la première page restait sur « Chargement… » sans fin.
 *
 * On compte donc le SILENCE : le temps passé à attendre depuis la première
 * demande encore en cours, ou depuis la dernière réponse. Assez long, il vaut
 * une première erreur : on sonde, et une sonde muette elle aussi conclut
 * aussitôt — la page de panne, avec « Réessayer ». Un serveur LENT répond,
 * même tard : chaque réponse remet le compte à zéro.
 *
 * Module pur : l'horloge et la minuterie sont chez l'appelant.
 */

/** Tant de silence, et l'on sonde, deux fois quatre secondes au plus : la page de panne paraît à trente. */
export const SERVER_SILENCE_MS = 22_000;

/** Un appel de la Famille (« Qui regarde ? », ouvrir un profil) sans réponse finit là : hors ligne, la page le dit. */
export const PROFILE_CALL_LIMIT_MS = 30_000;

export interface SilenceState {
  /** Combien de demandes sont encore en cours. */
  pending: number;
  /** Depuis quand on en attend, sans interruption ; `null` : aucune en cours. */
  waitingSince: number | null;
  /** La dernière réponse reçue pendant cette attente. */
  answeredAt: number | null;
}

/** On ne demande rien. */
export const SILENCE_IDLE: SilenceState = { pending: 0, waitingSince: null, answeredAt: null };

/** Une demande est partie, à `at`. */
export const silenceAsked = (state: SilenceState, at: number): SilenceState =>
  state.pending === 0 ? { pending: 1, waitingSince: at, answeredAt: null } : { ...state, pending: state.pending + 1 };

/** Une demande est close. `answered` : par une réponse, bonne ou mauvaise ; une coupure ou un abandon n'en est pas une. */
export function silenceClosed(state: SilenceState, now: number, answered: boolean): SilenceState {
  if (state.pending <= 1) return SILENCE_IDLE;
  return { ...state, pending: state.pending - 1, answeredAt: answered ? now : state.answeredAt };
}

/** Le compte repart de maintenant : l'app revient au premier plan, ou une sonde vient de partir. */
export const silenceRestarted = (state: SilenceState, now: number): SilenceState => ({ ...state, answeredAt: now });

/** Depuis quand le serveur se tait ; `null` : on ne lui demande rien. */
export function silenceSince({ waitingSince, answeredAt }: SilenceState): number | null {
  if (waitingSince === null) return null;
  return answeredAt === null ? waitingSince : Math.max(waitingSince, answeredAt);
}

/** Dans combien de temps le silence sera trop long (0 : il l'est) ; `null` : on n'attend rien. */
export function silenceDueIn(state: SilenceState, now: number): number | null {
  const since = silenceSince(state);
  return since === null ? null : Math.max(0, since + SERVER_SILENCE_MS - now);
}
