/**
 * Parité de la conversion SRT → WebVTT avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/subtitles/srt.rs`) — cas
 * communs `core/parity/playback/tracks.srt.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { srtToVtt } from "./srt";
import { parseVttCues } from "./vtt";

const FILES: Array<[string, string]> = [];
const add = (name: string, srt: string) => FILES.push([name, srt]);

// ── Des fichiers : fins de ligne, BOM, blancs autour ──
const SAMPLE = ["1", "00:00:01,500 --> 00:00:03,250", "Bonjour, <i>le monde</i>", "", "2", "00:01:02,000 --> 00:01:04,000", "Deuxième réplique, à 00:01:03,5", ""];
add("fichier en \\n", SAMPLE.join("\n"));
add("fichier en \\r\\n", SAMPLE.join("\r\n"));
add("fichier en \\r seul", SAMPLE.join("\r"));
add("fins de ligne mêlées", "1\r\n00:00:01,000 --> 00:00:02,000\rUn\n\r\n2\r\r\n00:00:03,000 --> 00:00:04,500\nDeux\r");
add("BOM en tête", `\uFEFF${SAMPLE.join("\r\n")}`);
add("deux BOM", `\uFEFF\uFEFF${SAMPLE.join("\n")}`);
add("BOM au milieu", "1\n\uFEFF00:00:01,000 --> 00:00:02,000\nUn");
add("blancs en tête et en queue", `\n\n  \t${SAMPLE.join("\n")}\n\n \u00A0\n`);
add("un WebVTT déjà formé", "WEBVTT\n\n00:00:01.000 --> 00:00:02.000\nOk\n");
add("rien", "");
add("des blancs seuls", " \n\t\r\n ");
add("une ligne de texte", "Bonjour");
add("réplique sans numéro", "00:00:01,000 --> 00:00:02,000\nUn");
add("texte en plusieurs lignes, balises", "1\n00:00:01,000 --> 00:00:02,000\n<b>Un</b>\n{\\an8}Deux\n- Trois, quatre");
add("coordonnées après la ligne de temps", "1\n00:00:01,000 --> 00:00:02,000 X1:100 X2:200 Y1:50,5 Y2:60\nUn");
add("hors ASCII", "1\n00:00:01,000 --> 00:00:02,000\nÇa, c'est « sûr » — 日本語 😀");

// ── La ligne de temps : ce qui en est une, ce qui n'en est pas ──
const LINES = [
  "00:00:01,500 --> 00:00:03,250", "0:00:01,500 --> 0:00:03,250", "000:00:01,500 --> 000:00:03,250", "100:00:01,500 --> 100:00:03,250",
  "00:0:01,500 --> 00:00:03,250", "00:000:01,500 --> 00:00:03,250", "00:00:1,500 --> 00:00:03,250", "00:00:001,500 --> 00:00:03,250",
  "00:00:01,5 --> 00:00:03,25", "00:00:01,5000 --> 00:00:03,2500", "00:00:01,500 --> 00:00:03,2500", "00:00:01, --> 00:00:03,250",
  "00:00:01.500 --> 00:00:03.250", "00:00:01.500 --> 00:00:03,250", "00:00:01,500 --> 00:00:03.250", "00:00:01;500 --> 00:00:03,250",
  "00:00:01,500-->00:00:03,250", "00:00:01,500\t-->\t00:00:03,250", "  00:00:01,500 --> 00:00:03,250  ", "\t\u00A0\u202800:00:01,500 --> 00:00:03,250",
  "\u008500:00:01,500 --> 00:00:03,250", "x00:00:01,500 --> 00:00:03,250", "00:00:01,500 -> 00:00:03,250", "00:00:01,500 -- > 00:00:03,250",
  "00:00:01,500 —> 00:00:03,250", "00:00:01,500", "00:00:01,500 est l'instant", "à 00:00:01,500 --> 00:00:03,250", "00:00:01,500 --> ",
  "00:00:01,500 -->", "00:00:01,500 --> 100:00:03,250", "00:00:01,500 --> 00:00:03,250 00:00:04,1 et 1:02:03,4567",
  "00:00:01,500 --> 00:00:03,250,750", "00:00:01,500 --> 0:0:3,250", "00:00:01,500 --> 00:00:03,250:00:04,5", "00:00:01,500 --> 12:34:56,7:89:01,2",
  "00:00:01,500 --> 00:00:03,", "00:00:01,500 --> ,250", "٠٠:٠٠:٠١,٥٠٠ --> 00:00:03,250", "00:00:01,500 --> ٠٠:٠٠:٠٣,٢٥٠", "00:00:01,500  \u3000 --> 00:00:03,250",
  "00:00:01,500x --> 00:00:03,250", "00:00:01,500 --> 00:00:03,250\t", "-00:00:01,500 --> 00:00:03,250", "+00:00:01,500 --> 00:00:03,250",
  "00:00:01,500 --> 1234:56:78,901", "00:00:01,500 --> 00:00:0a,250", "00:00:01,500 --> é00:00:03,250é", "1:23:45,6 --> 12:34:56,789",
];
for (const line of LINES) add(`ligne ${JSON.stringify(line)}`, `7\n${line}\nTexte, à 00:00:09,999\n`);

const INPUTS: ParityInput<{ srt: string }>[] = FILES.map(([name, srt]) => ({ name, input: { srt } }));

describe("SRT → WebVTT — parité", () => {
  parityCases("playback/tracks.srt.cases.json", INPUTS, ({ srt }) => {
    const vtt = srtToVtt(srt);
    // Le résultat, et ce que le lecteur de WebVTT du calque en tire.
    return { vtt, cues: parseVttCues(vtt) };
  });
});
