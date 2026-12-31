/**
 * Octave (mobile) — ce que le LANCEMENT décide avant la première image, module
 * PUR (ni React Native ni Expo, testé sous vitest) : s'ouvre-t-on dans Octave,
 * et sur quelle page. Le moteur n'est pas encore là : on lit ce qu'IL a gardé —
 * « Au démarrage, ouvrir » appliqué au dernier mode, et la photographie de la
 * disponibilité par identité. Les règles sont les siennes
 * (`octave.modeLaunch`, `core/…/octave/mode/{launch,startup}.rs`). On arrive
 * toujours sur l'accueil d'Octave, en haut.
 */

import { OCTAVE_BASE_PATH } from "../route/octavePaths";

export const SERVER_URL_KEY = "tentacle_server_url";
export const STORED_USER_KEY = "tentacle_user";

/** Les clés lues au démarrage, directement sur le disque (avant l'hydratation du stockage). */
export const OCTAVE_LAUNCH_READ_KEYS = ["tentacle_octave_mode", "tentacle_octave_startup", "tentacle_octave_launch", SERVER_URL_KEY, STORED_USER_KEY] as const;

/** Octave était-il là, la dernière fois qu'un serveur l'a dit ? Pour un serveur ET un compte (`octave.modeNow` la tient). */
export interface OctaveLaunchMirror {
  owner: string;
  available: boolean;
}

export function readLaunchMirror(raw: string | null | undefined): OctaveLaunchMirror | null {
  try {
    const { owner, available } = (JSON.parse(raw ?? "null") ?? {}) as Partial<Record<keyof OctaveLaunchMirror, unknown>>;
    return typeof owner === "string" && typeof available === "boolean" ? { owner, available } : null;
  } catch {
    return null;
  }
}

export interface MobileOctaveLaunch {
  /** Le lancement se fait DANS Octave : pas d'animation d'ouverture, la page gardée d'emblée. */
  inOctave: boolean;
  /** `<serveur>|<compte>` de la session gardée, ou null. */
  owner: string | null;
  /** Où arriver (null hors d'Octave). */
  path: string | null;
}

export const NOT_IN_OCTAVE: MobileOctaveLaunch = { inOctave: false, owner: null, path: null };

/** L'identité de la session gardée (profil de la Famille compris), lue dans `tentacle_user`. */
export function octaveOwnerOf(serverUrl: string | null | undefined, userRaw: string | null | undefined): string | null {
  if (!serverUrl || !userRaw) return null;
  try {
    const id = (JSON.parse(userRaw) as { Id?: unknown } | null)?.Id;
    return typeof id === "string" && id ? `${serverUrl}|${id}` : null;
  } catch {
    return null;
  }
}

export function decideMobileOctaveLaunch(values: Readonly<Record<string, string | null | undefined>>): MobileOctaveLaunch {
  const owner = octaveOwnerOf(values[SERVER_URL_KEY], values[STORED_USER_KEY]);
  const choice = values.tentacle_octave_startup;
  // Un choix inconnu, ou aucun : le mode où l'on était.
  const wanted = choice === "octave" || (choice !== "tentacle" && values.tentacle_octave_mode === "1");
  const mirror = readLaunchMirror(values.tentacle_octave_launch);
  // Jamais dit : on s'ouvre dedans, la porte tranche dès que le serveur répond.
  const inOctave = wanted && owner !== null && !(mirror?.owner === owner && !mirror.available);
  return { inOctave, owner, path: inOctave ? OCTAVE_BASE_PATH : null };
}
