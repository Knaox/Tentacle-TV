/** Les mots de la feuille « garder » : une version, un lot, ses saisons. */
import type { OfflineKeepSheet } from "@tentacle-tv/core/generated/OfflineKeepSheet";
import type { OfflineKeepTitle } from "@tentacle-tv/core/generated/OfflineKeepTitle";
import type { OfflineKeepVersion } from "@tentacle-tv/core/generated/OfflineKeepVersion";
import type { Say } from "../parts/words";
import { formatBytes } from "../formatBytes";

/** « Qualité d'origine » ; « Allégé 1080p ». */
export const versionName = (version: OfflineKeepVersion, t: Say): string =>
  version.id === "original" ? t("offline:sheetOriginal") : t("offline:versionLight", { height: (version.picture ?? version.id).replace(/\D/g, "") });

/** « 4K, 4,8 Go » ; « environ 710 Mo ». */
export function versionNote(version: OfflineKeepVersion, bytes: number | null, t: Say): string {
  const size = bytes === null ? t("offline:sizeUnknown") : version.id === "original" ? formatBytes(bytes) : t("offline:sheetAbout", { size: formatBytes(bytes) });
  return version.id === "original" && version.picture ? `${version.picture}, ${size}` : size;
}

export interface Season {
  key: string;
  name: string;
  titles: OfflineKeepTitle[];
}

/** Les titres d'une série, saison par saison, dans leur ordre ; les épisodes spéciaux ferment la marche. */
export function seasonsOf(titles: readonly OfflineKeepTitle[], t: Say): Season[] {
  const seasons = new Map<string, Season>();
  for (const title of titles) {
    const key = String(title.season ?? "");
    const name = title.season === 0 ? t("offline:seasonSpecials") : title.season === null ? (title.seasonName ?? "") : t("offline:seasonNumber", { number: title.season });
    const season = seasons.get(key) ?? { key, name, titles: [] };
    season.titles.push(title);
    seasons.set(key, season);
  }
  return [...seasons.values()].sort((a, b) => Number(a.key === "0") - Number(b.key === "0"));
}

/** Ce qu'il faut savoir avant de garder CETTE version, en phrases courtes. */
export function hintsOf(sheet: OfflineKeepSheet, version: string, audio: string | null, burnt: boolean, t: Say): string[] {
  const { notes } = sheet;
  if (version === "original") return notes.unplayableAudio.map((track) => t("offline:audioUnplayableWarning", { track }));
  const kept = sheet.audio.find((track) => track.id === audio)?.label ?? notes.lightAudio;
  return [
    notes.lightOnly ? t("offline:lightOnlyHint") : null,
    kept ? t("offline:audioKeptHint", { track: kept }) : null,
    sheet.imageSubtitles.length > 0 && !burnt ? t("offline:imageSubsHint") : null,
    notes.dolbyVision ? t("offline:dolbyVisionColorsHint") : null,
  ].filter((hint): hint is string => hint !== null);
}
