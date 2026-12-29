/**
 * Octave (mobile) — les réglages de l'APPAREIL d'Octave, les mêmes que ceux du bureau (mêmes clés, mêmes défauts :
 * `core/…/octave/mode/settings.rs`) : la page « Réglages d'Octave » les écrit, l'apparence, le hors ligne et la porte de « Qui
 * regarde ? » les lisent, dès la première image. Un défaut n'est jamais une réécriture : une clé déjà écrite garde son choix.
 */

import { LIQUID_GLASS_STORAGE_KEY } from "../../theme/liquidGlass";
import { setContinuous, useContinuous } from "../player/musicSettings";
import { deviceSetting } from "./deviceSetting";

export type OctaveTheme = "same" | "light" | "dark";
export type OctaveStartupChoice = "last" | "octave" | "tentacle";
export type LibraryAlbumSort = "recent" | "name" | "year";

/** Le choix gardé, s'il est de ceux-là ; sinon le premier, le défaut. */
const oneOf = <T extends string>(...choices: readonly [T, ...T[]]) => (raw: string | null): T => choices.find((choice) => choice === raw) ?? choices[0];
/** Allumé d'office : seul « 0 » coupe. */
const onUnlessCut = (raw: string | null): boolean => raw !== "0";

export const readOctaveStartup = oneOf<OctaveStartupChoice>("last", "octave", "tentacle");

/** « Tenir à jour les playlists gardées sur cet appareil » (le hors ligne d'Octave le lit). */
export const octaveAutoSync = deviceSetting<boolean>({ key: "tentacle_octave_offline_autosync", read: onUnlessCut, write: (value) => ({ setting: "autoSync", value }) });

/** « Lecture continue » : la file finie, des titres suggérés s'enchaînent. */
export const octaveContinuous = { use: useContinuous, set: setContinuous };

/** « Ne pas demander le code PIN au démarrage » (Octave seulement, la porte de « Qui regarde ? » le lit). */
export const octaveSkipLaunchPin = deviceSetting<boolean>({ key: "tentacle_octave_skip_launch_pin", read: onUnlessCut, write: (value) => ({ setting: "skipLaunchPin", value }) });

/** « Au démarrage, ouvrir » : dernier mode, Octave, Tentacle. */
export const octaveStartup = deviceSetting<OctaveStartupChoice>({ key: "tentacle_octave_startup", read: readOctaveStartup, write: (value) => ({ setting: "startup", value }) });

/** « Apparence d'Octave » : comme Tentacle, clair, sombre. */
export const octaveTheme = deviceSetting<OctaveTheme>({ key: "tentacle_octave_theme", read: oneOf<OctaveTheme>("same", "light", "dark"), write: (value) => ({ setting: "theme", value }) });

/** « Liquid Glass dans Octave » : absent, la valeur de Tentacle (allumée par défaut, comme sa clé). */
export const octaveLiquidGlass = deviceSetting<boolean>({
  key: "tentacle_octave_liquid_glass",
  read: (raw, storage) => (raw === null ? storage.getItem(LIQUID_GLASS_STORAGE_KEY) !== "false" : raw === "true"),
  write: (value) => ({ setting: "liquidGlass", value }),
});

/** Le tri des albums de la bibliothèque : la page s'ouvre dessus sans l'attendre. */
export const octaveAlbumSort = deviceSetting<LibraryAlbumSort>({ key: "tentacle_octave_album_sort", read: oneOf<LibraryAlbumSort>("recent", "name", "year"), write: (value) => ({ setting: "albumSort", value }) });
