/**
 * Parité des badges de qualité avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/cards/quality.rs`) : chaque cas est
 * l'intention `library.qualityBadges` (ou `library.fitQualityBadges`) telle
 * que la porte la reçoit.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem, MediaStream } from "../types/media";
import { fitQualityBadges, qualityBadgesOf, qualityBadgesOfStreams, type QualityBadge, type QualityBadgeKind } from "./qualityBadges";

const video = (extra: Partial<MediaStream> = {}): MediaStream =>
  ({ Type: "Video", Codec: "hevc", Index: 0, IsDefault: true, ...extra }) as MediaStream;
const audio = (extra: Partial<MediaStream> = {}): MediaStream =>
  ({ Type: "Audio", Codec: "truehd", Index: 1, IsDefault: false, ...extra }) as MediaStream;
const withStreams = (streams: MediaStream[]): MediaItem => ({ Id: "i", Name: "T", Type: "Movie", MediaStreams: streams }) as MediaItem;
const withSource = (streams: MediaStream[] | undefined): MediaItem =>
  ({ Id: "i", Name: "T", Type: "Movie", MediaSources: [{ Id: "s", Container: "mkv", ...(streams ? { MediaStreams: streams } : {}) }] }) as MediaItem;

const SIZES: Array<Partial<MediaStream>> = [
  {}, { Width: 1920, Height: 1080 }, { Width: 2560, Height: 1440 }, { Width: 3199, Height: 1999 },
  { Width: 3200, Height: 1340 }, { Width: 3840, Height: 1600 }, { Width: 1000, Height: 2000 }, { Width: 3840, Height: 2160 },
];
const RANGES: Array<Partial<MediaStream>> = [
  {}, { VideoRangeType: "SDR" }, { VideoRangeType: "HDR10" }, { VideoRangeType: "hdr10" },
  { VideoRangeType: "HDR10", Hdr10PlusPresentFlag: true }, { VideoRangeType: "HDR10Plus" }, { VideoRangeType: "HLG" },
  { VideoRangeType: "DOVI" }, { VideoRangeType: "DOVIWithHDR10" }, { VideoRangeType: "DOVIWithHLG" }, { VideoRangeType: "DOVIWithSDR" },
  { VideoRangeType: "DOVIInvalid" }, { VideoRangeType: "DOVIWithHDR10Plus" }, { VideoRangeType: "SomeHDRThing" }, { VideoRangeType: "Unknown" },
  { VideoRangeType: "" }, { VideoRangeType: "", DvProfile: 8 }, { VideoRangeType: 4 }, { VideoRangeType: 4, DvProfile: 0 },
  { VideoRangeType: 4, Hdr10PlusPresentFlag: true }, { DvProfile: 5 }, { Hdr10PlusPresentFlag: true }, { Hdr10PlusPresentFlag: false },
];
const AUDIOS: MediaStream[][] = [
  [], [audio()], [audio({ Profile: "Dolby TrueHD + Dolby Atmos" })], [audio({ DisplayTitle: "VO - TrueHD ATMOS 7.1" })],
  [audio({ Profile: "Atmosphère" })], [audio({ DisplayTitle: "Anglais (atmos)" })], [audio({ Profile: "xAtmos" }), audio({ DisplayTitle: "atmos_fr" })],
  [audio({ Codec: "ac3" }), audio({ Codec: "eac3", Profile: "Dolby Digital Plus + Dolby Atmos" })],
  [{ Type: "Subtitle", Codec: "srt", Index: 3, IsDefault: false, DisplayTitle: "Atmos" } as MediaStream],
];

const ITEMS: Array<{ name: string; items: MediaItem[] }> = [
  { name: "tailles d'image", items: SIZES.map((size) => withStreams([video(size)])) },
  { name: "plages dynamiques", items: RANGES.map((range) => withStreams([video({ Width: 3840, Height: 2160, ...range })])) },
  { name: "pistes audio", items: AUDIOS.map((tracks) => withStreams([video({ Width: 1920, Height: 1080 }), ...tracks])) },
  {
    name: "où lire les flux : la source par défaut, sinon les flux nus, sinon rien",
    items: [
      { Id: "i", Name: "T", Type: "Series" } as MediaItem,
      withSource(undefined),
      withSource([]),
      withSource([video({ Width: 3840, Height: 2160, VideoRangeType: "DOVIWithHDR10" }), audio({ Profile: "Dolby Atmos" })]),
      { ...withSource([video({ Width: 1280, Height: 720 })]), MediaStreams: [video({ Width: 3840, Height: 2160 })] } as MediaItem,
      { ...withStreams([video({ Width: 3840 })]), MediaSources: [] } as MediaItem,
      withStreams([]),
      withStreams([audio({ Profile: "Dolby Atmos" })]),
      withStreams([video({ Width: 1280 }), video({ Width: 3840, VideoRangeType: "DOVI" })]),
    ],
  },
];

const ALL: QualityBadgeKind[][] = [
  [], ["4k"], ["4k", "dolbyVision"], ["4k", "dolbyVision", "dolbyAtmos"], ["hdr10Plus", "dolbyAtmos"], ["hdr10"], ["hdr"],
];
const badgesOf = (kinds: QualityBadgeKind[]): readonly QualityBadge[] => {
  const streams: MediaStream[] = [video({
    ...(kinds.includes("4k") ? { Width: 3840 } : {}),
    ...(kinds.includes("dolbyVision") ? { VideoRangeType: "DOVI" } : kinds.includes("hdr10Plus") ? { VideoRangeType: "HDR10Plus" }
      : kinds.includes("hdr10") ? { VideoRangeType: "HDR10" } : kinds.includes("hdr") ? { VideoRangeType: "HLG" } : {}),
  }), ...(kinds.includes("dolbyAtmos") ? [audio({ Profile: "Dolby Atmos" })] : [])];
  return qualityBadgesOfStreams(streams);
};
const FITS: ParityInput<{ badges: QualityBadgeKind[]; maxWidth: number; prefixWidths: number[] }>[] = ALL.flatMap((badges) =>
  [0, 30, 60, 90, 120, 1000].flatMap((maxWidth) =>
    [[30, 60, 120], [31, 95, 96], [30]].map((prefixWidths) => ({
      name: `${badges.join("+") || "aucun"} dans ${maxWidth} (largeurs ${prefixWidths.join("/")})`,
      input: { badges, maxWidth, prefixWidths },
    })),
  ),
);

describe("badges de qualité — parité", () => {
  parityCases(
    "library/quality-badges.cases.json",
    ITEMS.map(({ name, items }) => ({ name, input: { items } })),
    (input) => input.items.map((item) => qualityBadgesOf(item) ?? null),
  );
  parityCases("library/fit-quality-badges.cases.json", FITS, ({ badges, maxWidth, prefixWidths }) =>
    fitQualityBadges(badgesOf(badges), maxWidth, (kept) => prefixWidths[kept.length - 1]),
  );
});
