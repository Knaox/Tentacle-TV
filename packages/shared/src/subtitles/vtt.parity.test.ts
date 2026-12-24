/**
 * Parité du lecteur de WebVTT avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/subtitles/vtt.rs`) — cas
 * communs `core/parity/playback/tracks.vtt.cases.json` et
 * `tracks.cueAt.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { cueAt, parseVttCues, type SubtitleCue } from "./vtt";

const HEAD = "WEBVTT\n\n";
/** Un fichier d'une réplique : sa ligne de temps, puis son texte. */
const one = (timeline: string, text = "Texte") => `${HEAD}${timeline}\n${text}\n`;

const FILES: Array<[string, string]> = [];
const add = (name: string, vtt: string) => FILES.push([name, vtt]);

// ── Le fichier : en-tête, blocs, fins de ligne, BOM ──
const SAMPLE = ["WEBVTT", "", "NOTE ceci --> n'est pas une cue", "", "2", "00:00:05.000 --> 00:00:06.000", "Deuxième", "", "1", "00:00:01,000 --> 00:00:02,000", "Première", ""];
add("fichier en \\n", SAMPLE.join("\n"));
add("fichier en \\r\\n", SAMPLE.join("\r\n"));
// Un `\r` est retiré, jamais changé en fin de ligne : tout le fichier n'est qu'une ligne.
add("fichier en \\r seul", SAMPLE.join("\r"));
add("fins de ligne mêlées", "WEBVTT\r\n\r\n00:00:01.000 --> 00:00:02.000\nA\r\n\n00:00:03.000 --> 00:00:04.000\r\nB\rC\n");
add("BOM en tête", `\uFEFF${one("00:00:01.000 --> 00:00:02.000")}`);
add("deux BOM", `\uFEFF\uFEFF${one("00:00:01.000 --> 00:00:02.000")}`);
add("BOM devant une réplique", `${HEAD}\uFEFF00:00:01.000 --> 00:00:02.000\nA\n`);
add("sans en-tête", "00:00:01.000 --> 00:00:02.000\nA\n\n00:00:03.000 --> 00:00:04.000\nB");
add("en-tête titré, métadonnées", "WEBVTT - Titre\nKind: captions\nLanguage: fr\n\n00:00:01.000 --> 00:00:02.000\nA");
add("en-tête collé à une réplique", "WEBVTT\n00:00:01.000 --> 00:00:02.000\nA");
add("en-tête en minuscules", "webvtt\n00:00:01.000 --> 00:00:02.000\nA");
add("WEBVTTX n'est pas l'en-tête", "WEBVTTX\n00:00:01.000 --> 00:00:02.000\nA");
for (const block of ["NOTE", "NOTE texte", "NOTE\nsur deux lignes --> flèche", "NOTES\n00:00:01.000 --> 00:00:02.000\nA", "NOTE:\n00:00:01.000 --> 00:00:02.000\nA", "NOTE_1\n00:00:01.000 --> 00:00:02.000\nA", "STYLE\n::cue { color: red }", "REGION\nid:r1 --> x", "STYLE-2\n00:00:01.000 --> 00:00:02.000\nA", "Note\n00:00:01.000 --> 00:00:02.000\nA", "NOTEé\n00:00:01.000 --> 00:00:02.000\nA"]) {
  add(`bloc ${JSON.stringify(block)}`, `${HEAD}${block}\n\n00:00:07.000 --> 00:00:08.000\nSuite\n`);
}
add("trois fins de ligne et plus", "WEBVTT\n\n\n\n00:00:01.000 --> 00:00:02.000\nA\n\n\n00:00:03.000 --> 00:00:04.000\nB\n\n\n\n");
add("une seule fin de ligne entre deux répliques", `${HEAD}00:00:01.000 --> 00:00:02.000\nA\n00:00:03.000 --> 00:00:04.000\nB`);
add("une ligne de blancs ne sépare pas", `${HEAD}00:00:01.000 --> 00:00:02.000\nA\n \n00:00:03.000 --> 00:00:04.000\nB`);
add("fins de ligne en tête", "\n\n\nWEBVTT\n\n00:00:01.000 --> 00:00:02.000\nA");
add("une fin de ligne en tête", "\n00:00:01.000 --> 00:00:02.000\nA");
add("identifiants", `${HEAD}intro\n00:00:01.000 --> 00:00:02.000\nA\n\n42\n00:00:03.000 --> 00:00:04.000\nB\n\nid --> flèche\n00:00:05.000 --> 00:00:06.000\nC`);
add("texte avec une flèche", `${HEAD}00:00:01.000 --> 00:00:02.000\nA --> B\nC`);
add("réplique sans texte", `${HEAD}00:00:01.000 --> 00:00:02.000\n\n00:00:03.000 --> 00:00:04.000\nB`);
add("texte vide après nettoyage", `${HEAD}00:00:01.000 --> 00:00:02.000\n{\\fad(200,200)}   \n\n00:00:03.000 --> 00:00:04.000\n<i> </i>`);
add("répliques dans le désordre, débuts égaux", `${HEAD}00:00:05.000 --> 00:00:06.000\nC\n\n00:00:01.000 --> 00:00:09.000\nA1\n\n00:00:01.000 --> 00:00:02.000\nA2\n\n00:00:03.000 --> 00:00:04.000\nB\n\n00:01.000 --> 00:00:01.500\nA3`);
add("rien", "");
add("HTML d'erreur", "<html>404</html>");
add("en-tête seul", "WEBVTT");
add("en-tête et fins de ligne", "WEBVTT\n\n");
add("fins de ligne seules", "\n\n\n");
add("du texte sans flèche", "Bonjour\ntout le monde\n\nEncore");

// ── La ligne de temps ──
const TIMELINES = [
  "00:00:01.000 --> 00:00:04.000", "01:05.500 --> 01:07.000", "1:2:3.5 --> 1:2:4", "00:00:01,000 --> 00:00:02,000", "00:00:01 --> 00:00:02",
  "100:00:00.000 --> 100:00:01.000", "00:00:02.9996 --> 00:00:04.0004", "00:00:01.000-->00:00:02.000", "00:00:01.000\t-->\t00:00:02.000",
  "  00:00:01.000  -->  00:00:02.000  ", "00:00:01.000 -->\u00A000:00:02.000\u00A0line:10%", "00:00:01.000 --> 00:00:02.000 --> 00:00:03.000",
  "-->", "--> 00:00:02.000", "00:00:01.000 -->", "00:00:01.000 --> ", "00:00:01.000 --> x", "x --> 00:00:02.000", "00:00:01.000 -> 00:00:02.000",
  "-00:00:01.000 --> 00:00:02.000", "-1:00.000 --> 00:02.000", "0x10:00.000 --> 0x11:00.000", "1e1:00.000 --> 1e1:01.000", "00:00:1e1 --> 00:00:2e1",
  "Infinity:00:00.000 --> 00:00:02.000", "00:00:01.000 --> 00:00:Infinity", "00:00:NaN --> 00:00:02.000", "00:00:01.000xyz --> 00:00:02.000xyz",
  "00:00:01.000 --> 00:00:02.000extra", "00 :00: 01.000 --> 00:00:02.000", "00:00:01.5,5 --> 00:00:02,5,5", ":01 --> :02", "::1 --> ::2",
  "1 --> 2", "00:00:00:01.000 --> 00:00:00:02.000", "٠٠:٠٠:٠١.٠٠٠ --> 00:00:02.000", "00:00:05.000 --> 00:00:01.000", "+00:00:01.000 --> +00:00:02.000",
  "cue1 00:00:01.000 --> 00:00:02.000", "00:00:.5 --> 00:00:1.", "1e400:00:00.000 --> 00:00:02.000", "00:00:01.000 --> 00:00:02.000 ",
];
for (const timeline of TIMELINES) add(`ligne de temps ${JSON.stringify(timeline)}`, one(timeline));

// ── Les réglages de la réplique, et l'ancrage que le texte demande ──
const SETTINGS = [
  "line:10%", "line:39.9%", "line:40%", "line:60%", "line:60.01%", "line:0%", "line:-10%", "line:-0%", "line:100%", "line:5", "line:-1", "line:10%,start",
  "align:middle line:50%", "align:start line:50% position:10%", "position:10% line:x line:20%", "line:90% line:10%", "LINE:10%", "xline:10%",
  "line:10.%", "line:.5%", "line:1e1%", "line:%", "line:10 %", "line:\t10%", "position:10%\tline:10%", "line:010.50%", "line:10.5.5%", "align:line:10%",
  "vertical:rl", "line:10%line:90%", "line:99999999999999999999%", "line:39.999999999999999999%",
];
for (const settings of SETTINGS) add(`réglages ${JSON.stringify(settings)}`, one(`00:00:01.000 --> 00:00:04.000 ${settings}`));
for (const [settings, text] of [["line:10%", "{\\an2}Bas"], ["line:50%", "{\\an8}Haut"], ["line:90%", "{\\an5}Milieu"], ["", "{\\a6}Haut"], ["line:10%", "{\\an8"], ["line:50%", "a{\\an1}b"]] as const) {
  add(`ancrage ${JSON.stringify(settings)} et ${JSON.stringify(text)}`, one(`00:00:01.000 --> 00:00:04.000 ${settings}`, text));
}

// ── Le texte (le détail du découpage : `tags.parity.test.ts`) ──
const TEXTS = [
  "<i>Italique</i> &amp; <b>gras</b> <u>sous</u>", "{\\an8}{\\i1}Signe{\\i0} normal", "Ligne 1\\NLigne 2 {\\pos(960,80)}suite", "<v Bob><c.yellow>Coul</c> <00:00:02.500>karaoké",
  "&lt;i&gt; affiché", "Ligne A<br>Ligne B\nLigne C", "  des blancs  \n\tpartout\t", "- Tu viens ?\n- Non.", "Ça, c'est « sûr » — 100 % !", "日本語の字幕\n二行目", "😀",
  "<i>sur\ndeux lignes</i>", "{\\i1}a\nb{\\i0}c", "a\n{\\an8}b", "<b>gras\n\nplus loin</b>",
];
for (const text of TEXTS) add(`texte ${JSON.stringify(text)}`, one("00:00:01.000 --> 00:00:04.000", text));

const VTT_INPUTS: ParityInput<{ vtt: string }>[] = FILES.map(([name, vtt]) => ({ name, input: { vtt } }));

// ── La réplique de l'instant ──
const cuesOf = (vtt: string) => parseVttCues(vtt);
const LISTS: Array<[string, SubtitleCue[]]> = [
  ["aucune réplique", []],
  ["une réplique", cuesOf(one("00:00:01.000 --> 00:00:02.000", "A"))],
  ["deux répliques", cuesOf(`${HEAD}00:00:01.000 --> 00:00:02.000\nA\n\n00:00:05.000 --> 00:00:06.000\nB\n`)],
  ["cinq répliques jointives", cuesOf(`${HEAD}${[0, 1, 2, 3, 4].map((n) => `00:00:0${n}.000 --> 00:00:0${n + 1}.000\n{\\an8}<i>R${n}</i>`).join("\n\n")}`)],
  ["répliques qui se recouvrent", cuesOf(`${HEAD}00:00:01.000 --> 00:00:10.000\nLongue\n\n00:00:02.000 --> 00:00:03.000\nA\n\n00:00:04.000 --> 00:00:05.000\nB\n\n00:00:06.000 --> 00:00:07.000\nC`)],
  // Hors de `parseVttCues` : une liste que personne n'a triée, une réplique à l'envers.
  ["liste non triée", [{ start: 5, end: 6, lines: [[{ text: "B" }]], anchor: "bottom" }, { start: 1, end: 2, lines: [[{ text: "A", bold: true }]], anchor: "top" }, { start: 3, end: 0, lines: [[{ text: "C" }]], anchor: "middle" }]],
];
const TIMES: Array<number | "NaN" | "Infinity" | "-Infinity"> = [-1, 0, 0.5, 0.999, 1, 1.5, 2, 2.001, 3, 3.5, 4, 4.5, 5, 5.5, 6, 6.5, 7, 9, 10, 1e9, "NaN", "Infinity", "-Infinity"];
const AT_INPUTS: ParityInput<{ cues: SubtitleCue[]; t: number | string }>[] = [];
for (const [name, cues] of LISTS) for (const t of TIMES) AT_INPUTS.push({ name: `${name}, t = ${t}`, input: { cues, t } });

describe("lecteur de WebVTT — parité", () => {
  parityCases("playback/tracks.vtt.cases.json", VTT_INPUTS, ({ vtt }) => parseVttCues(vtt));
  // NaN et l'infini ne tiennent pas en JSON : ils voyagent par leur nom.
  parityCases("playback/tracks.cueAt.cases.json", AT_INPUTS, ({ cues, t }) => {
    const cue = cueAt(cues, Number(t));
    return { index: cue ? cues.indexOf(cue) : null, cue };
  });
});
