/**
 * Parité du découpage d'une réplique avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracks/subtitles/tags.rs`) — cas
 * communs `core/parity/playback/tracks.subtitleTags.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { tokenizeCueText } from "./tags";

const RAW: string[] = [
  // Les cas des tests d'origine.
  "<i>Italique</i> &amp; <b>gras</b> <u>sous</u>", "{\\an8}{\\i1}Signe{\\i0} normal", "{\\an8\\b1}Multi-tags",
  "Ligne 1\\NLigne 2 {\\pos(960,80)}suite", "{\\fad(200,200)}   ", "<v Bob><c.yellow>Coul</c> <00:00:02.500>karaoké",
  "&lt;i&gt; affiché", "{\\a6}{\\b1}Gras{\\r} normal {\\b700}épais", "Ligne A<br>Ligne B\nLigne C", "{\\an8}BEEETAILLERE",
  "{\\pos(960,80)}{\\c&HFFFFFF&}{\\fad(200,200)}Bonjour", "5 &lt; 7", "Premiere\\NSeconde",
  // L'ancrage : le premier gagne, la casse compte, les blancs autour du tag non.
  "{\\an8}{\\an2}x", "{\\a6\\an2}x", "{\\an2}x{\\an8}", "{\\an}x", "{\\a}x", "{\\AN8}x", "{\\an8 }x", "{ \\an8}x", "{\\an 8}x", "{\\an08}x",
  "{\\an8\\}x", "{an8}x", "{x\\an8}x", "{\\an8\\pos(1,2)\\i1}x", "{\\a100}x", "{\\a-1}x", "{\\anx}x", "x{\\an5}", "{\\an5}",
  // Le gras : 1, ou une graisse de 700 et plus.
  "{\\b0}x", "{\\b1}x", "{\\b2}x", "{\\b400}x", "{\\b699}x", "{\\b700}x", "{\\b900}x", "{\\b01}x", "{\\b}x", "{\\b1x}x", "{\\b-1}x", "{\\b1.5}x",
  "{\\bord2}x", "{\\blur3}x", "{\\be1}x", `{\\b${"9".repeat(400)}}x`, "{\\b1}a{\\b0}b{\\b700}c{\\b400}d", "{\\B1}x",
  // Italique, souligné, retour au style de base.
  "{\\i1}x", "{\\i0}x", "{\\i2}x", "{\\i}x", "{\\i1 }x", "{\\I1}x", "{\\u1}x", "{\\u0}x", "{\\u2}x", "{\\i1\\u1\\b1}x", "{\\i1}a{\\u1}b{\\i0}c{\\u0}d",
  "{\\r}x", "{\\b1}a{\\r}b", "{\\b1\\i1\\u1}a{\\rStyle}b", "{\\r\\b1}x", "{\\b1\\r}x", "{\\i1}a{\\rnd3}b", "{\\an8\\i1}a{\\r}b",
  // Commentaires, accolades et chevrons sans fermant, imbriqués.
  "{commentaire}x", "{}x", "{\\}x", "{\\\\}x", "{\\an8", "\\an8}", "{{\\an8}}x", "{a{\\i1}c}x", "<<i>>x", "<i", "i>", "<>x", "< i>x", "<i >x",
  "<i\n>x", "a < b > c", "a<b", "a>b", "{<i>}x", "<{\\i1}>x", "{{{{", "<<<<", "}{", "><", "{\\i1}<b>{x}</b>y", "a{b<c}d>e", "<a{b>c}d",
  // Balises HTML : b / i / u, saut de ligne, tout le reste retiré.
  "<b>x", "<B>x</B>y", "</b >x", "</ b>x", "<b/>x", "a<br>b", "a<BR>b", "a<br/>b", "a<br />b", "a<br  /  >b", "a<br\n/>b", "a<br\u00A0/>b",
  "a<br/ >b", "a<bra>b", "<body>x", "<b.loud>x", "<i.c1.c2>x", "<u attr=\"x\">y", "<b>a<i>b<u>c</u>d</i>e</b>f", "<i><i>x</i>y</i>z",
  "<font color=\"#ff0000\">rouge</font>", "<c.yellow.bg_blue>x</c>", "<v Roger Bingham>x", "<ruby>漢<rt>kan</rt></ruby>", "a<00:00:02.500>b",
  "<İ>x", "<\u0131>x", "<i\u2028>x", "<i\t>x", "<b\u00A0>x", "<i.>x", "<i>>x", "<bi>x", "</i>x", "<U>x</u>y", "<i>a</b>b", "<i/>x", "<I.x>y</I>z",
  // Entités : décodées après le retrait des balises, `&amp;` en dernier.
  "&amp;", "&lt;b&gt;x&lt;/b&gt;", "&amp;lt;", "&quot;x&quot;", "l&#39;eau", "l&apos;eau", "&nbsp;x&nbsp;", "a&nbsp;b", "&AMP;", "&amp", "&#x27;",
  "&&amp;&", "&lt;br&gt;", "&amp;nbsp;", "&lt;&amp;gt;", "&amp;amp;", "&apos&#39;;", "<i>&lt;</i>&gt;", "&lt;{\\i1}&gt;", "&nbsp;", "a &nbsp; b",
  // Résidus ASS dans le texte.
  "a\\Nb", "a\\nb", "a\\hb", "a\\\\Nb", "\\N\\N", "a\\N", "\\Na", "\\h\\h a \\h", "a\\Hb", "a\\", "\\", "a\\N{\\i1}b", "{\\i1}a\\Nb{\\i0}c",
  "a\\\\hb", "a\\N\\nb", "\\h", "a\\N \\N b", "{\\b1}a\\N{\\b0}\\Nb",
  // Fins de ligne et blancs : les bouts d'une ligne sont rognés, pas l'entre-segments.
  "a\nb", "a\n\nb", "\n", "  a  ", " <i> a </i> ", "a <i>b</i> c", "<i> </i>a", "a<i> </i>", "\ta\u00A0", "a\rb", "a\r\nb", "\uFEFFa", "a\u2028b",
  "x \n y", " \n \n ", "<i> a</i> <b>b </b>", "a <i> </i> b", "<b> </b><i> </i>x<u> </u>", "a\u3000", "\u0085a\u0085", "a\u200Bb ",
  // Fusion de segments de même style.
  "a{\\pos(1,2)}b", "<i>a</i><i>b</i>", "<b>a</b>b<b>c</b>", "{\\i1}a{\\i1}b", "a<x>b<y>c", "<i>a<b></b>b</i>", "<b>a</b><i>b</i><u>c</u>",
  // Hors ASCII.
  "Ça va, élève ?", "日本語の字幕", "😀 <i>😀</i>", "Привет", "مرحبا", "e\u0301te\u0301", "{\\i1}é{\\i0}è", "«\u00A0Bonjour\u00A0»", "<b>ß</b>\u017F",
  // Rien.
  "", " ", "{}", "<>", "{\\an8}{\\i1}", "<i></i>", "\\N", "&nbsp;\\h",
];

const INPUTS: ParityInput<{ raw: string }>[] = RAW.map((raw) => ({
  name: raw.length > 60 ? `${JSON.stringify(raw.slice(0, 60))}… (${raw.length})` : JSON.stringify(raw),
  input: { raw },
}));

describe("découpage d'une réplique — parité", () => {
  parityCases("playback/tracks.subtitleTags.cases.json", INPUTS, ({ raw }) => tokenizeCueText(raw));
});
