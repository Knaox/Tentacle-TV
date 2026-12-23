/**
 * Parité du coût d'un son décodé avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/device/audio_cost.rs`) — cas communs
 * `core/parity/playback/device.audioCost.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { audioCostCodec, audioDecodeCostPerMille, type AudioCostSource } from "./audioDecodeCost";

/** Les codecs : ceux de la table, leurs alias, la casse, l'inconnu, l'absent — et deux noms qu'un objet JavaScript hérite. */
const CODECS: Array<string | null | undefined> = [
  "aac", "AAC", "ac3", "eac3", "e-ac-3", "EC-3", "dts", "DTS", "dca", "dts-hd", "dtshd", "mlp", "truehd", "TrueHD", "flac", "opus", "mp3",
  "vorbis", "alac", "pcm_s16le", "inconnu", "", null, undefined, "constructor", "__proto__",
];

/** Ce qui nomme la variante d'un DTS : profil, puis titre affiché. `\bma\b` et `\bxll\b` sont des mots ASCII entiers. */
const LABELS: Array<Pick<AudioCostSource, "Profile" | "DisplayTitle">> = ([
  {}, { Profile: "DTS" }, { Profile: "DTS-HD MA" }, { Profile: "DTS-HD Master Audio" }, { Profile: "DTS-HD HRA" }, { Profile: "DTS:X" },
  { DisplayTitle: "English - DTS:X - 7.1" }, { DisplayTitle: "dts-x" }, { Profile: "XLL" }, { Profile: "xllx" }, { Profile: "MA" },
  { DisplayTitle: "Mama" }, { DisplayTitle: "Format ma" }, { Profile: "ma-7.1" }, { Profile: "éMA" }, { Profile: "MAé" }, { Profile: "ma_x" },
  { Profile: "5ma" }, { DisplayTitle: "(Ma)" }, { Profile: null, DisplayTitle: null }, { Profile: "DTS-HD", DisplayTitle: "MA" },
  { Profile: "DTS-HD", DisplayTitle: "Master" }, { Profile: "Dolby TrueHD + Dolby Atmos" }, { Profile: "LC", DisplayTitle: "Français - AAC - Stéréo" },
  { Profile: "dts-hd  ma" }, { Profile: "DTS-HD\tMA" }, { Profile: "", DisplayTitle: "" }, { Profile: "x", DisplayTitle: "ma" }, { Profile: "MA", DisplayTitle: "x" },
] as unknown[]) as Array<Pick<AudioCostSource, "Profile" | "DisplayTitle">>;

const CHANNELS: Array<number | null | undefined> = [undefined, 6, 2, 8, 1, 0, -2, null, 7.1, 5.5];
const RATES: Array<number | null | undefined> = [undefined, 48_000, 44_100, 96_000, 192_000, 0, -1, null, 22_050.5];

const INPUTS: ParityInput<AudioCostSource>[] = [];
const add = (audio: AudioCostSource) => {
  const input = JSON.parse(JSON.stringify(audio)) as AudioCostSource;
  INPUTS.push({ name: JSON.stringify(input), input });
};
// Chaque codec face à tous les canaux et à toutes les fréquences, les libellés à tour de rôle.
CODECS.forEach((Codec, codecIndex) => {
  CHANNELS.forEach((Channels, channelIndex) => {
    const label = LABELS[(codecIndex + channelIndex) % LABELS.length];
    add({ Codec, Channels, SampleRate: RATES[(codecIndex * 3 + channelIndex) % RATES.length], ...label } as AudioCostSource);
  });
});
// La famille DTS face à tous les libellés : c'est elle que le libellé départage.
for (const Codec of ["dts", "DCA", "dts-hd", "truehd"]) {
  LABELS.forEach((label, index) => add({ Codec, Channels: CHANNELS[index % CHANNELS.length], ...label } as AudioCostSource));
}

describe("coût d'un son décodé — parité", () => {
  parityCases("playback/device.audioCost.cases.json", INPUTS, (audio) => {
    const cost = audioDecodeCostPerMille(audio);
    // Un NaN ne tient pas en JSON : dit `null` (les deux noms hérités d'un objet JavaScript).
    return { codec: audioCostCodec(audio), cost: Number.isNaN(cost) ? null : cost };
  });
});
