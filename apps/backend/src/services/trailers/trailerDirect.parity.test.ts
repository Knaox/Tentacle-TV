/**
 * Parité des règles du SON et du MAÎTRE d'une bande-annonce YouTube avec le
 * cœur Rust (`core/crates/tentacle-core/src/discovery/{trailer_audio,
 * trailer_master,trailer_master_audio}.rs`) : en connexion directe, c'est le
 * cœur qui lit le maître et tranche la piste — jamais un doublage par IA.
 * Cas communs : `core/parity/discovery/trailerAudio*.cases.json`,
 * `trailerMaster.cases.json`. Le relais du serveur réécrit chaque adresse vers
 * lui ; le cœur les garde telles quelles : ici `uriFor` rend l'adresse amont.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { audioInventory, audioTagOf, chooseAudio, decodeXtags, urlXtags, type AudioInventory, type AudioTag } from "./audioTracks";
import { AUTO_DUBBED_AUDIO_URLS, AUTO_DUBBED_MASTER, BASE, GV, HUMAN_DUBBED_MASTER, audioFormatUrl } from "./audioTracks.fixtures";
import { parseMaster, renderMaster, type RelayMaster } from "./hlsPlaylists";

type Attrs = { xtags?: string; uri?: string; name?: string; language?: string };
const ATTRS: Attrs[] = [
  {}, { language: "fr" }, { name: "Français (France) - dubbed-auto" }, { name: "English - Auto-Dubbed", language: "en" },
  { xtags: "ChQKBWFjb250EgtkdWJiZWQtYXV0bwoNCgRsYW5nEgVmci1GUg" }, { xtags: "ChEKBWFjb250EghvcmlnaW5hbAoNCgRsYW5nEgVlbi1VUw", language: "de" },
  { xtags: "Cg8KBWFjb250EgZkdWJiZWQKCgoEbGFuZxICZnI", uri: `${GV}/itag/234/sgoap/itag%3D140%3Bxtags%3Dacont%3Doriginal:lang%3Den/index.m3u8` },
  { uri: `${GV}/itag/233/sgoap/itag%3D140%3Bxtags%3Dacont%3Ddubbed-auto:lang%3Dde-DE/index.m3u8` },
  { uri: audioFormatUrl(139, "acont%3Ddubbed-auto%3Alang%3Dfr-FR") }, { uri: audioFormatUrl(140, "drc%3D1"), language: "en-US" },
  { uri: audioFormatUrl(140) }, { uri: "https://h.test/v?XTAGS=acont%253Ddescriptive%253Alang%253Den" },
  { uri: "https://h.test/v?xtags=acont%3Ddubbed-auto-x%3Blang%3Dja&x=1" }, { uri: "https://h.test/v?xtags=&acont=dubbed" },
  { uri: "https://h.test/v?xtags=acont%3D%ZZ:lang%3Dfr" }, { uri: "https://h.test/v?xtags=acont=original:lang= fr :vide=:=seul" },
  { xtags: "pas du base64 !!", language: "it" }, { xtags: "", uri: "", name: "", language: "" },
  { xtags: "CgcKBWFjb250", name: "x - dubbed-auto" }, { xtags: "ChQKBWFjb250EgtEVUJCRUQtQVVUTwoNCgRsYW5nEgVmci1GUg" },
];
const tagCases: ParityInput<Attrs>[] = ATTRS.map((input, index) => ({ name: `piste ${index + 1}`, input }));

const TAGS: AudioTag[][] = [
  [], [{ content: "original", lang: "en-US" }], [{ content: "dubbed-auto", lang: "fr-FR" }, { content: "original", lang: "en-US" }],
  [{ content: "dubbed", lang: "es" }, { content: "dubbed", lang: "fr" }, { content: "original", lang: "en" }],
  [{ content: "dubbed", lang: "fr-CA" }, { content: "dubbed", lang: "fr-FR" }], [{ content: "original" }, { content: "dubbed" }],
  [{ content: "unknown", lang: "fr" }, { content: "descriptive", lang: "en" }], [{ content: "original", lang: "" }, { content: "original", lang: "ja" }],
];
const WANTED: Array<string | null | undefined> = ["fr", "fr-FR", "FR", "en", "", null, undefined];
const choiceCases: ParityInput<{ tags: AudioTag[]; lang?: string | null }>[] = TAGS.flatMap((tags, index) => WANTED.map((lang, rank) => ({
  name: `pistes ${index + 1} — langue ${rank + 1}`, input: lang === undefined ? { tags } : { tags, lang },
})));

const inventoryCases: ParityInput<{ urls: string[] }>[] = [
  AUTO_DUBBED_AUDIO_URLS, [audioFormatUrl(140)], [], [audioFormatUrl(139, "acont%3Ddubbed%3Alang%3Dfr"), audioFormatUrl(140, "acont%3Ddubbed%3Alang%3Dfr")],
  [audioFormatUrl(139, "acont%3Doriginal%3Alang%3Den"), audioFormatUrl(139, "acont%3Doriginal%3Alang%3Dfr"), audioFormatUrl(139, "acont%3Ddescriptive%3Alang%3Den")],
].map((urls, index) => ({ name: `formats ${index + 1}`, input: { urls } }));

/** Un maître à une seule piste, sous-titres déclarés, une variante VP9, une 4K, une adresse relative. */
const PLAIN_MASTER = [
  "#EXTM3U", "#EXT-X-VERSION:6", "#EXT-X-INDEPENDENT-SEGMENTS",
  `#EXT-X-MEDIA:URI="${GV}/itag/234/index.m3u8",TYPE=AUDIO,GROUP-ID="234",NAME="Default",DEFAULT=YES,AUTOSELECT=YES`,
  `#EXT-X-MEDIA:URI="${GV}/itag/233/index.m3u8",TYPE=AUDIO,GROUP-ID="233",NAME="Default",DEFAULT=YES,AUTOSELECT=YES`,
  `#EXT-X-MEDIA:URI="${GV}/vtt/index.m3u8",TYPE=SUBTITLES,GROUP-ID="vtt",NAME="English",LANGUAGE="en"`,
  '#EXT-X-STREAM-INF:BANDWIDTH=742303,CODECS="avc1.4D401E,mp4a.40.2",RESOLUTION=640x360,AUDIO="234",SUBTITLES="vtt",CLOSED-CAPTIONS=NONE', `${GV}/itag/230/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=175297,CODECS="avc1.4D400C,mp4a.40.5",RESOLUTION=256x144,AUDIO="233",CLOSED-CAPTIONS="cc"', `${GV}/itag/269/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=536284,CODECS="vp09.00.21.08,mp4a.40.2",RESOLUTION=640x360,AUDIO="234"', `${GV}/itag/605/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=2500000,CODECS="mp4a.40.2,avc1.640028",RESOLUTION=1920x1080,AUDIO="234"', `${GV}/itag/270/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=9000000,CODECS="avc1.640033,mp4a.40.2",RESOLUTION=3840x2160,AUDIO="234"', `${GV}/itag/313/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=1362848,RESOLUTION=854x480,AUDIO="234"', `${GV}/itag/231/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=99,CODECS="avc1.4D400C"', "#EXT-X-ENDLIST", "",
].join("\r\n");
/** Des variantes MUXÉES (clients web), chacune sa piste : une originale, un doublage automatique. */
const MUXED_MASTER = [
  "#EXTM3U",
  '#EXT-X-STREAM-INF:BANDWIDTH=800000,CODECS="avc1.4D401E,mp4a.40.2",RESOLUTION=640x360,YT-EXT-AUDIO-CONTENT-ID="en.4"', `${GV}/itag/93/xtags/acont%3Doriginal%3Alang%3Den/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=800001,CODECS="avc1.4D401E,mp4a.40.2",RESOLUTION=640x360,YT-EXT-AUDIO-CONTENT-ID="fr-FR.10"', `${GV}/itag/93/xtags/acont%3Ddubbed-auto%3Alang%3Dfr-FR/index.m3u8`,
  '#EXT-X-STREAM-INF:BANDWIDTH=1500000,CODECS="avc1.4D401F,mp4a.40.2",RESOLUTION=1280x720,YT-EXT-AUDIO-CONTENT-ID="de.3"', `${GV}/itag/95/index.m3u8`,
].join("\n");
const ONLY_AUTO = AUTO_DUBBED_MASTER.split("\n").filter((line) => !line.includes("original")).join("\n");

interface MasterInput { text: string; base: string; lang?: string | null; inventory?: AudioInventory; heights: Array<number | null> }
const HEIGHTS = [null, 720, 360, 1080, 99];
const DE_INVENTORY: AudioInventory = { original: "en", dubbed: ["de"], autoDubbed: ["fr-FR"] };
const masterCases: ParityInput<MasterInput>[] = [
  { name: "doublages automatiques — français", input: { text: AUTO_DUBBED_MASTER, base: BASE, lang: "fr", heights: HEIGHTS } },
  { name: "doublages automatiques — sans langue", input: { text: AUTO_DUBBED_MASTER, base: BASE, heights: [null] } },
  { name: "doublages humains — français", input: { text: HUMAN_DUBBED_MASTER, base: BASE, lang: "fr-FR", heights: HEIGHTS } },
  { name: "doublages humains — allemand", input: { text: HUMAN_DUBBED_MASTER, base: BASE, lang: "de", heights: [null, 720] } },
  { name: "doublages humains — espagnol", input: { text: HUMAN_DUBBED_MASTER, base: BASE, lang: "ES", heights: [1080] } },
  { name: "une seule piste", input: { text: PLAIN_MASTER, base: BASE, lang: "fr", heights: [null, 360, 144, 480, 1080] } },
  { name: "que des doublages automatiques", input: { text: ONLY_AUTO, base: BASE, lang: "fr", heights: [null] } },
  { name: "variantes muxées — sans inventaire", input: { text: MUXED_MASTER, base: BASE, lang: "fr", heights: [null, 360] } },
  { name: "variantes muxées — inventaire, allemand", input: { text: MUXED_MASTER, base: BASE, lang: "de", inventory: DE_INVENTORY, heights: [null] } },
  { name: "variantes muxées — inventaire, français", input: { text: MUXED_MASTER, base: BASE, lang: "fr", inventory: DE_INVENTORY, heights: [null] } },
  { name: "pas un maître", input: { text: "#EXTM3U\n#EXTINF:4,\nseg.ts\n", base: BASE, heights: [null] } },
  { name: "une page d'erreur", input: { text: "<html>403</html>", base: BASE, heights: [null] } },
  { name: "vide", input: { text: "", base: BASE, heights: [null] } },
];

/** Ce que le cœur rend d'un maître : la piste retenue, les hauteurs, et le texte donné au lecteur par qualité. */
function direct(master: RelayMaster | null, heights: Array<number | null>) {
  if (!master) return null;
  const upstream = new Map([...master.variants, ...master.audio].map((entry) => [entry.key, entry.upstream]));
  const uriFor = (key: string) => upstream.get(key) ?? "";
  return {
    audioChoice: master.audioChoice,
    heights: [...new Set(master.variants.map((variant) => variant.height))].filter((height) => height > 0).sort((a, b) => b - a),
    texts: heights.map((height) => renderMaster(master, uriFor, height ?? undefined)),
  };
}

describe("son et maître d'une bande-annonce YouTube — parité", () => {
  parityCases("discovery/trailerAudioTag.cases.json", tagCases, (attrs) => ({
    tag: audioTagOf(attrs), url: Object.entries(attrs.uri ? urlXtags(attrs.uri) : {}), xtags: Object.entries(attrs.xtags ? decodeXtags(attrs.xtags) : {}),
  }));
  parityCases("discovery/trailerAudioChoice.cases.json", choiceCases, ({ tags, lang }) => chooseAudio(tags, lang));
  parityCases("discovery/trailerAudioInventory.cases.json", inventoryCases, ({ urls }) => audioInventory(urls) ?? null);
  parityCases("discovery/trailerMaster.cases.json", masterCases, ({ text, base, lang, inventory, heights }) =>
    direct(parseMaster(text, base, { serverLang: lang, inventory }), heights));
});
