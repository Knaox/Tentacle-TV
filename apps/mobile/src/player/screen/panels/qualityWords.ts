import type { SourceQuality } from "@tentacle-tv/core/generated/SourceQuality";

/** Un débit, comme on le lit : « 20 Mb/s », « 2,5 Mb/s ». */
export function bitrateText(bps: number, locale: string): string {
  const mbps = Math.round(bps / 100_000) / 10;
  const text = Number.isInteger(mbps) ? String(mbps) : mbps.toFixed(1);
  return `${locale.startsWith("fr") ? text.replace(".", ",") : text} Mb/s`;
}

/** Ce que vaut la source : « 4K, Dolby Vision, Atmos ». Vide : Jellyfin n'en dit rien. */
export function sourceText(source: SourceQuality | null): string {
  if (!source) return "";
  const range = source.isDolbyVision ? "Dolby Vision" : source.isHDR ? "HDR" : "";
  return [source.resolution, range, source.isDolbyAtmos ? "Atmos" : ""].filter(Boolean).join(", ");
}
