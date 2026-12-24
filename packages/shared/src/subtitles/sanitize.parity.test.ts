/**
 * Parité du nettoyage d'un WebVTT avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/subtitles/sanitize.rs`) —
 * cas communs `core/parity/playback/tracks.sanitize.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { sanitizeVtt } from "./sanitize";

const HEAD = "WEBVTT\n\n";
const FILES: Array<[string, string]> = [];
const add = (name: string, vtt: string) => FILES.push([name, vtt]);
const cue = (text: string, timeline = "00:00:01.000 --> 00:00:02.000") => `${HEAD}${timeline}\n${text}`;

// ── Les cas des tests d'origine ──
add("ancrage ASS en réglage de réplique", `${HEAD}00:00:05.000 --> 00:00:07.000\n{\\an8}BEEETAILLERE`);
add("le bas reste au navigateur", cue("En bas"));
add("\\an5 centré", cue("{\\an5}Au milieu"));
add("italique et gras gardés", cue("{\\i1}penche{\\i0} et <b>gras</b>"));
add("balisage décoratif retiré", cue("{\\pos(960,80)}{\\c&HFFFFFF&}{\\fad(200,200)}Bonjour"));
add("chevrons du dialogue échappés", cue("5 &lt; 7"));
add("\\N en vraie ligne", cue("Premiere\\NSeconde"));
add("horodatages reformatés", cue("Texte", "01:02:03.456 --> 01:02:05.999"));
add("jamais une milliseconde à 1000", cue("Texte", "00:00:02.9996 --> 00:00:04.000"));
add("la retenue jusqu'aux heures", cue("Texte", "00:59:59.9999 --> 01:00:01.000"));
add("rien", "");
add("HTML d'erreur", "<html>404</html>");
add("en-tête seul", HEAD);
add("ordre des répliques", `${HEAD}00:00:03.000 --> 00:00:04.000\nDeux\n\n00:00:01.000 --> 00:00:02.000\nUn`);

// ── Les horodatages : arrondi à la milliseconde, retenues, bornes ──
const STAMPS = [
  "00:00:00.000", "00:00:00.0004", "00:00:00.0005", "00:00:00.9994", "00:00:00.9995", "00:00:59.9994", "00:00:59.9995", "00:59:59.9995",
  "09:59:59.9995", "99:59:59.9996", "100:00:00.000", "123:45:56.789", "2777:46:40.000", "00:00:01", "00:01.5", "1:2:3", "00:00:01,250",
  "00:00:1.0005", "00:00:0.0015", "00:00:2.675", "00:00:1.005", "00:00:61", "00:61:00.000", "00:00:3600.5", "90:00.000", "-1:00:00.000",
  "00:00:-5", "-0:-0:-0", "1e3:00:00.000", "1e15:00:00.000", "1e18:00:00.000", "1e300:00:00.000", "1e304:0:0", "00:00:1e21", "00:00:1e22",
  "00:00:0.1e1", "0x10:00:00.000", "00:00:8.0000000000000001", "00:00:4503599627370.4961", "00:00:9007199254740.993", "24:00:00.000",
];
STAMPS.forEach((stamp, index) => {
  const other = STAMPS[(index * 7 + 3) % STAMPS.length] as string;
  add(`de ${stamp} à ${other}`, cue("Texte", `${stamp} --> ${other}`));
});

// ── Le texte : styles imbriqués, échappement, lignes ──
const TEXTS = [
  "<b>g</b>", "<i>i</i>", "<u>s</u>", "<b><i>gi</i></b>", "<b><u>gs</u></b>", "<i><u>is</u></i>", "<b><i><u>gis</u></i></b>", "<u><i><b>sig</b></i></u>",
  "{\\b1\\i1\\u1}tout{\\r} rien", "a <i>b</i> c <b>d</b> e <u>f</u>", "<i>sur\ndeux lignes</i>", "a\\Nb\\Nc", "a<br>b", "a & b", "a &amp; b", "a &amp;amp; b",
  "a < b", "a > b", "a <> b", "&lt;i&gt;pas italique&lt;/i&gt;", "<i>&lt;&gt;&amp;</i>", "5 &lt; 7 &gt; 3", "\"guillemets\" &quot;x&quot; l&apos;eau",
  "a&nbsp;b", "&nbsp;bords&nbsp;", "\\hbords\\h", "<v Bob>Salut</v>", "<c.jaune>Couleur</c>", "<00:00:01.500>karaoké <00:00:01.800>suite",
  "<font color=\"#ff0000\">rouge</font> &amp; <font>bleu</font>", "{\\k20}ka{\\k30}ra{\\k10}oké", "{\\move(1,2,3,4)}{\\blur2}flou", "Ça, c'est « sûr » — 100 % !",
  "日本語の字幕", "😀 <b>😀</b>", "- Tu viens ?\n- <i>Non.</i>", "{\\an8}<i> </i>", "   ", "{\\an7}haut gauche", "{\\an4}milieu gauche", "{\\an1}bas gauche",
  "{\\a10}milieu ancien", "{\\a2}bas ancien", "x{\\an9}y{\\an1}z", "<b>a</b><b>b</b>", "<b>a</b> <b>b</b>", "<i>a<b>b</b>c</i>",
];
for (const text of TEXTS) add(`texte ${JSON.stringify(text)}`, cue(text));

// ── Les réglages de la réplique, face à l'ancrage du texte ──
for (const [settings, text] of [["line:10%", "Haut"], ["line:50%", "Milieu"], ["line:90%", "Bas"], ["line:39.99%", "Haut"], ["line:60.01%", "Bas"], ["align:start position:10%", "Rien"], ["line:10%", "{\\an2}Bas quand même"], ["line:90%", "{\\an8}Haut quand même"], ["line:5", "Index de ligne"]] as const) {
  add(`réglages ${JSON.stringify(settings)}, texte ${JSON.stringify(text)}`, cue(text, `00:00:01.000 --> 00:00:02.000 ${settings}`));
}

// ── Des fichiers entiers ──
add("fichier Jellyfin, CRLF, identifiants, NOTE", ["WEBVTT", "", "NOTE produit par le serveur", "", "1", "00:00:01,000 --> 00:00:02,500", "{\\an8}<i>Générique</i>", "", "2", "00:00:03.000 --> 00:00:04.000 line:50%", "- Un\\N- Deux", "", "3", "00:00:05.000 --> 00:00:06.000", "{\\fad(1,2)}", ""].join("\r\n"));
add("BOM, répliques dans le désordre, débuts égaux", `\uFEFF${HEAD}00:00:05.000 --> 00:00:06.000\nC\n\n00:00:01.000 --> 00:00:09.000\nA1\n\n00:00:01.000 --> 00:00:02.000\nA2`);
add("répliques illisibles au milieu", `${HEAD}00:00:01.000 --> 00:00:02.000\nA\n\nx --> y\nPerdue\n\n00:00:03.000 --> 00:00:04.000\nB`);
add("toutes les répliques vides", `${HEAD}00:00:01.000 --> 00:00:02.000\n{\\an8}\n\n00:00:03.000 --> 00:00:04.000\n<i></i>`);
add("fins de ligne \\r seules", "WEBVTT\r\r00:00:01.000 --> 00:00:02.000\rA\r");
add("sans en-tête", "00:00:01.000 --> 00:00:02.000\nA");

const INPUTS: ParityInput<{ vtt: string }>[] = FILES.map(([name, vtt]) => ({ name, input: { vtt } }));

describe("nettoyage d'un WebVTT — parité", () => {
  parityCases("playback/tracks.sanitize.cases.json", INPUTS, ({ vtt }) => sanitizeVtt(vtt));
});
