/**
 * Parité de la baisse de qualité avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/quality/{drop,drop_text}.rs`), et
 * de ses primitives JavaScript : `Number(texte)`, `decodeURIComponent`,
 * `toFixed`, `Intl.NumberFormat` (`js_*.rs`).
 *
 * ⚠️ Les débits ne sont écrits ici qu'en français et en anglais, langue
 * DONNÉE : sans langue, JavaScript prend celle du système (le cœur écrit
 * alors à l'anglaise) ; une autre langue a ses propres signes, que le cœur ne
 * connaît pas (dit dans `js_number_format.rs`).
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import {
  conversionLowersQuality, formatMbps, qualityDrop, qualityDropKey, qualityDropText, servedBitrate, servedReasons,
  type QualityDrop, type QualityDropInput,
} from "./qualityDrop";

/** Une levée de `decodeURIComponent` (un `%` mal formé) se dit par son code, comme un refus du cœur. */
function attempt<T>(run: () => T): { ok: T } | { error: string } {
  try {
    return { ok: run() };
  } catch (error) {
    if (error instanceof URIError) return { error: "malformed_uri" };
    throw error;
  }
}

const url = (query: string) => `/videos/x/master.m3u8?MediaSourceId=a&${query}&PlaySessionId=p`;
const VIDEO = { Type: "Video", BitRate: 13_600_000, Width: 1920, Height: 1080 };
const SOURCES: unknown[] = [
  { Bitrate: 14_000_000, MediaStreams: [VIDEO] },
  { Bitrate: 14_000_000, MediaStreams: [{ Type: "Audio", BitRate: 640_000 }, VIDEO] },
  { Bitrate: 130_000_000 },
  { Bitrate: 0, MediaStreams: [{ Type: "Video", BitRate: 0, Width: 0, Height: 0 }] },
  { MediaStreams: [{ Type: "Video", Width: 3840, Height: 2160 }] },
  { Bitrate: 9_000_000, MediaStreams: [{ Type: "Video", BitRate: 8_000_000, Height: 720 }] },
  { Bitrate: 5_000_000, MediaStreams: [{ Type: "Audio", BitRate: 320_000 }] },
  { Bitrate: null, MediaStreams: null },
  null,
  undefined,
];
const QUERIES = [
  "VideoBitrate=4608000&AudioBitrate=192000&TranscodeReasons=ContainerBitrateExceedsLimit",
  "VideoBitrate=3616000&AudioBitrate=384000",
  "VideoBitrate=1808000&AudioBitrate=192000&TranscodeReasons=ContainerBitrateExceedsLimit",
  "VideoBitrate=8000000&AudioBitrate=384000&TranscodeReasons=AudioCodecNotSupported",
  "VideoBitrate=119616000&AudioBitrate=384000&TranscodeReasons=ContainerBitrateExceedsLimit",
  "VideoBitrate=8000000&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=8000000&TranscodeReasons=VideoRangeTypeNotSupported",
  "VideoBitrate=8000000&TranscodeReasons=SubtitleCodecNotSupported,AudioCodecNotSupported",
  "VideoBitrate=13600000&MaxHeight=720&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=13600000&MaxWidth=1280&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=149872000&AudioBitrate=128000&TranscodeReasons=VideoCodecNotSupported,AudioCodecNotSupported",
  "VideoBitrate=13600000&TranscodeReasons=SubtitleCodecNotSupported",
  "VideoBitrate=12000000&TranscodeReasons=ContainerNotSupported,AudioCodecNotSupported",
  "VideoBitrate=12000000&TranscodeReasons=VideoCodecTagNotSupported",
  "VideoBitrate=8000000",
  "videobitrate=3616000&audiobitrate=384000&transcodereasons=VideoBitrateNotSupported",
  "VideoBitrate=&AudioBitrate=128000",
  "AudioBitrate=128000",
  "VideoBitrate=abc&TranscodeReasons=RefFramesNotSupported",
  // `Number` lit un exposant et un hexadécimal : 8 Mb/s tous les deux.
  "VideoBitrate=8e6&TranscodeReasons=InterlacedVideoNotSupported",
  "VideoBitrate=0x7A1200&TranscodeReasons=AnamorphicVideoNotSupported",
  "VideoBitrate=8000000&TranscodeReasons=VideoBitrateNotSupported%2CVideoLevelNotSupported",
  "VideoBitrate=8000000&TranscodeReasons=%20VideoProfileNotSupported%20",
  // Un `%` mal formé : `decodeURIComponent` lève, à l'endroit où la règle le lit.
  "VideoBitrate=8000000&TranscodeReasons=%E0%A4%A",
  "VideoBitrate=%zz&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=8000000&AudioBitrate=%&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=13600000&MaxWidth=%FF&MaxHeight=720&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=8000000&MaxHeight=1080&MaxWidth=1920&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=13000000&MaxHeight=1080&MaxWidth=1280&TranscodeReasons=VideoLevelNotSupported",
  "VideoBitrate=Infinity&TranscodeReasons=VideoCodecNotSupported",
  "VideoBitrate=-5&TranscodeReasons=VideoCodecNotSupported",
  "TranscodeReasons=&VideoBitrate=8000000",
  // La première occurrence fait foi, et un nom plus long n'en est pas une.
  "xVideoBitrate=1&VideoBitrate=8000000&TranscodeReasons=VideoCodecNotSupported&TranscodeReasons=SubtitleCodecNotSupported",
  "VideoBitrate=8000000&AudioBitrate=1.5e5&MaxHeight=%37%32%30&TranscodeReasons=Video%43odecNotSupported",
];
const DECLARED: unknown[] = [
  undefined, [], ["ContainerBitrateExceedsLimit"], "AudioCodecNotSupported, VideoCodecNotSupported", "",
  [" VideoRangeTypeNotSupported "], ["", "ANAMORPHICVIDEONOTSUPPORTED"], "videoBitrateNotSupported", null,
];
const REQUESTED = [120_000_000, null, 4_800_000, 9_000_000, 4_000_000];
const CAPS = [null, { measuredBps: 6_000_000 }, { measuredBps: null }, { measuredBps: 0 }, { measuredBps: 11_000_000 }];

const DROP_INPUTS: ParityInput<QualityDropInput>[] = [];
const push = (name: string, input: unknown) => DROP_INPUTS.push({ name, input: input as QualityDropInput });
push("hors du mode Auto", { auto: false, requestedBps: 120_000_000, cap: { measuredBps: 6_000_000 }, source: SOURCES[0], served: null });
push("lecture directe sans plafond", { auto: true, requestedBps: 120_000_000, cap: null, source: SOURCES[0], served: null });
push("lecture directe plafonnée", { auto: true, requestedBps: null, cap: { measuredBps: 6_000_000 }, source: SOURCES[0] });
push("rien de servi, rien de connu", { auto: true, requestedBps: null, cap: null });
push("adresse vide", { auto: true, requestedBps: 4_800_000, cap: null, source: SOURCES[0], served: { TranscodingUrl: "", TranscodeReasons: ["VideoCodecNotSupported"] } });
push("servi sans adresse", { auto: true, requestedBps: 4_800_000, cap: null, source: SOURCES[0], served: { TranscodeReasons: "ContainerBitrateExceedsLimit" } });
// Chaque adresse, cinq fois : la demande, le plafond, la source et les raisons déclarées à tour de rôle.
QUERIES.forEach((query, queryIndex) => {
  for (let turn = 0; turn < 5; turn++) {
    const index = queryIndex * 5 + turn;
    const input = {
      auto: index % 11 !== 10,
      requestedBps: REQUESTED[index % REQUESTED.length],
      cap: CAPS[(queryIndex + turn * 2) % CAPS.length],
      source: SOURCES[turn === 0 ? 0 : index % SOURCES.length],
      served: { TranscodingUrl: url(query), TranscodeReasons: DECLARED[turn === 0 ? 0 : index % DECLARED.length] },
    };
    push(`${query} · n° ${index}`, input);
  }
});

const BPS = [
  0, 50_000, 250_000, 350_000, 949_999, 950_000, 1_450_000, 2_675_000, 6_400_000, 8_250_000, 9_949_999, 9_950_000, 9_999_999,
  10_000_000, 14_200_000, 14_500_000, 15_500_000, 999_500_000, 1_234_500_000, 12_345_678_900, 0.5, 1e27, 2e28, -6_450_000,
  -40_000, 13_600_000, 123_456_789,
];
/**
 * Les balises de l'interface, quelques régions, et celles qu'`Intl` refuse (le nombre s'écrit alors par
 * `toFixed`). Sans « fr-CH », dont les signes changent d'une version d'ICU à l'autre (le cœur suit CLDR 48).
 */
const LOCALES = [
  "fr", "en", "fr-FR", "en-US", "en-GB", "FR", "Fr-fr", "fr-CA", "fr-BE", "fra", "fre", "eng", "en-latn-us", "fr-FR-x-priv",
  "fr-u-nu-latn", "en-t-fr", "fr-LU", "en-DE", "en-ZA", "en-CH", "en-IN", "en-FR", "en-Latn-IN", "eng-de-1996", "fra-ca",
  "en-199", "en-0011", "fr_FR", "", "x", "fr-", "c", "root", "12", "français", "en US", " en", "en-USA", "en-A", "en-u",
  "i-klingon", "en-u-nu-latn-u-ca-gregory", "en-abcde-ABCDE", "fr-FR\n",
];
const MBPS_INPUTS: ParityInput<{ bps: number; locale: string }>[] = [];
BPS.forEach((bps, bpsIndex) => {
  LOCALES.forEach((locale, localeIndex) => {
    // Chaque débit en français et en anglais ; les autres balises à tour de rôle.
    if (localeIndex < 2 || (bpsIndex + localeIndex) % 5 === 0) MBPS_INPUTS.push({ name: `${bps} b/s · ${JSON.stringify(locale)}`, input: { bps, locale } });
  });
});

const DROPS: QualityDrop[] = [
  { cause: "network", measuredBps: 6_000_000, neededBps: 14_000_000 },
  { cause: "network", measuredBps: 5_000_000, neededBps: 9_000_000 },
  { cause: "network", measuredBps: 949_999, neededBps: 123_456_789 },
  { cause: "remoteLimit", limitBps: 4_000_000 },
  { cause: "remoteLimit", limitBps: 8_000_000 },
  { cause: "remoteLimit", limitBps: 3_949_999 },
  { cause: "remoteLimit", limitBps: 3_950_000 },
  { cause: "remoteLimit", limitBps: 49_999 },
  { cause: "remoteLimit", limitBps: 12_345_678_900 },
  { cause: "server", conversion: "videoFormat" },
  { cause: "server", conversion: "hdr" },
  { cause: "server", conversion: "subtitles" },
];
const TEXT_INPUTS: ParityInput<{ drop: QualityDrop; locale: string }>[] = [];
for (const drop of DROPS) {
  for (const locale of ["fr", "en", "fr-FR", "fr_FR"]) TEXT_INPUTS.push({ name: `${JSON.stringify(drop)} · ${locale}`, input: { drop, locale } });
}

const NUMBERS = [
  "", " ", " 12 ", "1e3", "0x10", "1_000", "+5", "-0", ".5", "5.", "Infinity", "-Infinity", "+Infinity", "infinity", "1e", "0b11",
  "0o17", "-0x10", "12px", "１２", " 12﻿", "1.e3", ".e3", "0x", "1e+3", "1E-2", "00012", "1,5", "0X1f", "NaN", "inf",
  "1e1000", "-1e1000", "0.1e-400", "+.5e1", "+", "-", ".", "1 2", "0b12", "0o8", "\n8\t", "8000000", "13600000.5", "0.1", "-.5e-3",
  "9007199254740993", "0xFFFFFFFFFFFFFFFFF", "0B101", "0O7", "1e+", "e3", "++1", "1.2.3", " 8 ", "4608000 ",
];
const ESCAPES = [
  "", "abc", "a%20b+c", "%C3%A9t%c3%a9", "%F0%9F%98%80", "déjà %2C", "%00", "%7E%7e", "100%25", "VideoCodecNotSupported%2CAudio",
  "%", "%2", "%zz", "%C3", "%C3%28", "%C3A9", "%80", "%FF", "%C0%80", "%ED%A0%80", "%F8%88%80%80%80", "%E2%82", "%F4%90%80%80",
  "a%é", "%E2%82%AC", "%e2%82%ac%", "%F4%8F%BF%BF", "%EF%BF%BD", "%41%42%43", "%2525", "été%",
];

describe("baisse de qualité — parité", () => {
  parityCases("playback/quality.drop.cases.json", DROP_INPUTS, (input) => {
    const drop = attempt(() => qualityDrop(input));
    return {
      drop,
      key: "ok" in drop && drop.ok ? qualityDropKey(drop.ok) : null,
      reasons: attempt(() => servedReasons(input.served)),
      bitrate: attempt(() => servedBitrate(input.served)),
      lowers: attempt(() => conversionLowersQuality(input.source, input.served)),
    };
  });

  parityCases("playback/quality.formatMbps.cases.json", MBPS_INPUTS, ({ bps, locale }) => formatMbps(bps, locale));

  parityCases("playback/quality.dropText.cases.json", TEXT_INPUTS, ({ drop, locale }) => {
    const text = qualityDropText(drop, locale);
    return { key: qualityDropKey(drop), text, valueOrder: Object.keys(text.values) };
  });

  // `Number` rend des valeurs que JSON n'écrit pas (NaN, ±Infinity, -0) : mises à plat en texte.
  parityCases("playback/quality.jsNumber.cases.json", NUMBERS.map((text) => ({ name: JSON.stringify(text), input: text })), (text) => {
    const value = Number(text);
    return Object.is(value, -0) ? "-0" : String(value);
  });

  parityCases("playback/quality.jsDecodeUri.cases.json", ESCAPES.map((text) => ({ name: JSON.stringify(text), input: text })), (text) =>
    attempt(() => decodeURIComponent(text)));
});
