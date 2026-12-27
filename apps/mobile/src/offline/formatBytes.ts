import { i18n } from "@tentacle-tv/shared";

const MIB = 1024 * 1024;
const GIB = MIB * 1024;

/** Une taille, écrite comme le moteur écrit les siennes (`size_text`) : « 4,8 Go », « 710 Mo ». */
export function formatBytes(bytes: number | null | undefined): string {
  if (bytes == null || !Number.isFinite(bytes) || bytes < 0) return i18n.t("offline:sizeUnknown");
  if (bytes < GIB) return `${Math.max(1, Math.round(bytes / MIB))} ${i18n.t("offline:unitMiB")}`;
  const value = (bytes / GIB).toFixed(1);
  return `${i18n.language.startsWith("en") ? value : value.replace(".", ",")} ${i18n.t("offline:unitGiB")}`;
}
