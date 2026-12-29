/** Les mots de la feuille « garder » : le moteur dit les phrases ; ici, ce que les choix de la feuille y changent. */
import type { OfflineKeepSheet } from "@tentacle-tv/core/generated/OfflineKeepSheet";
import type { OfflineKeepVersion } from "@tentacle-tv/core/generated/OfflineKeepVersion";
import { phraseText, type Say } from "../parts/words";
import { formatBytes } from "../formatBytes";

/** « 4K, 4,8 Go » ; « environ 710 Mo ». */
export function versionNote(version: OfflineKeepVersion, bytes: number | null, t: Say): string {
  const size = bytes === null ? t("offline:sizeUnknown") : version.id === "original" ? formatBytes(bytes) : t("offline:sheetAbout", { size: formatBytes(bytes) });
  return version.id === "original" && version.picture ? `${version.picture}, ${size}` : size;
}

/** Ce qu'il faut savoir avant de garder CETTE version, avec la piste et l'incrustation choisies. */
export function hintsOf(sheet: OfflineKeepSheet, version: string, audio: string | null, burnt: boolean, t: Say): string[] {
  const track = sheet.audio.find((one) => one.id === audio)?.label ?? sheet.notes.lightAudio;
  return sheet.hints
    .filter((hint) => hint.light === (version !== "original") && !(hint.when === "unburnt" && burnt) && !(hint.when === "audio" && !track))
    .map(({ when, phrase }) => phraseText(when === "audio" ? { ...phrase, params: { ...phrase.params, track: track! } } : phrase, t));
}
