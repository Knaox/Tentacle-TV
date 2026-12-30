import { defaultMediaStreams, qualityBadgesOfStreams, type MediaItem, type MediaStream } from "@tentacle-tv/shared";

/**
 * Les ÉTIQUETTES d'un titre sur les téléviseurs (« Mue TV ») : « 4K », « HDR »,
 * « Atmos », « VF · VOSTFR » — trois au plus, l'image d'abord, puis le son, puis
 * les langues. Elles sont lues dans les flux de sa source par défaut ; sans
 * flux (une série, une liste légère), aucune. Module pur.
 */
export const TV_TAGS_MAX = 3;

/** La plage de l'image et le son, dans les mots courts de la TV. */
const WORDS: Readonly<Record<string, string>> = { "4k": "4K", dolbyVision: "Dolby Vision", hdr10Plus: "HDR", hdr10: "HDR", hdr: "HDR", dolbyAtmos: "Atmos" };

/** « fre », « fra », « fr-FR » : la même langue. */
const FAMILY: Readonly<Record<string, string>> = { fre: "fr", fra: "fr", eng: "en", jpn: "ja", ger: "de", deu: "de", spa: "es", ita: "it", por: "pt", kor: "ko", chi: "zh", zho: "zh", rus: "ru" };

function languageOf(stream: MediaStream): string | null {
  const code = (stream.Language ?? "").toLowerCase().split("-")[0];
  if (!code || code === "und") return null;
  return FAMILY[code] ?? code;
}

/** Une piste sans paroles, dite telle par son fichier (ISO 639-2 : « zxx »). */
const SPEECHLESS = "zxx";

/**
 * Dans quelles langues on peut le voir, pour qui lit l'interface en `language`.
 * En français, les mots du salon : « VF · VOSTFR », « VF », « VO · ST FR »,
 * « Sans dialogue » ; une VO sans rien en français ne s'écrit pas. Ailleurs, les codes : « EN · JA », « JA · SUB EN ».
 */
function languageTag(streams: readonly MediaStream[], language: string): string | null {
  const own = language.slice(0, 2).toLowerCase();
  const audio = streams.filter((stream) => stream.Type === "Audio").map(languageOf);
  const subtitled = streams.some((stream) => stream.Type === "Subtitle" && languageOf(stream) === own);
  const french = own === "fr";
  if (audio.length === 0 || audio.every((code) => code === SPEECHLESS)) return french ? "Sans dialogue" : "No dialogue";
  const spoken = [...new Set(audio.filter((code): code is string => code !== null && code !== SPEECHLESS))];
  if (spoken.length === 0) return null;
  const dubbed = spoken.includes(own);
  if (!french) {
    const codes = [...(dubbed ? [own] : []), ...spoken.filter((code) => code !== own)].slice(0, 2).map((code) => code.toUpperCase());
    return dubbed || !subtitled ? codes.join(" · ") : `${codes[0]} · SUB ${own.toUpperCase()}`;
  }
  if (!dubbed) return subtitled ? "VO · ST FR" : null;
  if (spoken.length === 1) return "VF";
  return subtitled ? "VF · VOSTFR" : "VF · VO";
}

export function tvTags(item: MediaItem | null | undefined, language: string): string[] {
  const streams = defaultMediaStreams(item) ?? [];
  const video = streams.find((stream) => stream.Type === "Video");
  if (!video) return [];
  const quality = qualityBadgesOfStreams(streams).map((badge) => WORDS[badge.kind] ?? badge.label);
  const sharp = !quality.includes("4K") && (video.Width ?? 0) >= 1280 ? ["HD"] : [];
  const spoken = languageTag(streams, language);
  return [...sharp, ...quality, ...(spoken ? [spoken] : [])].slice(0, TV_TAGS_MAX);
}

/** L'horloge d'un temps : « 3:18 », « 1:02:09 » — une reprise, la durée d'un épisode. */
export function tvClock(ticks: number): string {
  const seconds = Math.max(0, Math.round(ticks / 10_000_000));
  const hours = Math.floor(seconds / 3600);
  const two = (value: number) => String(value).padStart(2, "0");
  const minutes = Math.floor((seconds % 3600) / 60);
  return hours > 0 ? `${hours}:${two(minutes)}:${two(seconds % 60)}` : `${minutes}:${two(seconds % 60)}`;
}
