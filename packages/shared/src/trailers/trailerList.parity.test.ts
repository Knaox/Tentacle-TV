/**
 * Parité des règles de LISTE des bandes-annonces avec le cœur Rust
 * (`core/crates/tentacle-core/src/discovery/{trailer_list,trailer_youtube_id}.rs`) :
 * ce qu'un libellé dit d'une vidéo, et l'identifiant YouTube d'une adresse —
 * `core/parity/discovery/trailerList*.cases.json`. En connexion directe, c'est
 * le cœur qui applique ces règles à ce que Jellyfin sait.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { hasSubtitleMark, parseYouTubeId, trailerKind, trailerLangFit, trailerOrdinal } from "./trailerList";

const ID = "dQw4w9WgXcQ";

const URLS: Array<string | undefined> = [
  `https://www.youtube.com/watch?v=${ID}`, `https://www.youtube.com/watch?feature=share&v=${ID}&t=3`,
  `https://www.youtube.com/watch?v=court&v=${ID}`, `https://www.youtube.com/watch?a=1&v=${ID}&v=tropcourt`,
  `https://m.youtube.com/watch?app=desktop&v=a_b-c_d-e_f`, `https://www.youtube.com/watch?v=${ID}extra`,
  `https://youtu.be/${ID}?t=1`, `https://www.youtube.com/embed/${ID}`, `https://www.youtube.com/v/${ID}`,
  `https://www.youtube.com/shorts/${ID}`, `plugin://plugin.video.youtube/play/?video_id=${ID}`,
  `plugin://plugin.video.youtube/?action=play_video&video_id=${ID}`, `https://example.org/?video_id=court&video_id=${ID}`,
  `https://www.youtube.com/watch?v=trop-court`, "https://www.youtube.com/watch?list=abc", `https://www.youtube.com/watch?av=${ID}`,
  `texte\nhttps://www.youtube.com/watch?v=${ID}`, `https://www.youtube.com/watch?x=1\r&v=${ID}`,
  `https://www.youtube.com/watch?x=é&v=${ID}`, `https://youtu.be/court https://youtu.be/${ID}`,
  `https://www.youtube.com/watch?u=youtube.com/watch?v=${ID}`, "https://vimeo.com/123456", "", undefined, "youtube.com/watch?",
  `&v=${ID} youtube.com/watch?x`, `https://www.youtube.com/embed/court/https://www.youtube.com/embed/${ID}`,
];

const NAMES: Array<string | undefined> = [
  undefined, "", "Official Trailer", "Bande-annonce VF", "Bande annonce [VOST]", "Trailer VOSTFR", "Bande-annonce V.O. ST FR",
  "Bande-annonce sous-titrée", "Trailer (English subtitled)", "Trailer subbed", "Bande-annonce VO", "Version originale",
  "Bande-annonce officielle (2) VF", "Official Trailer #2", "Trailer 2", "Trailer n°3", "Teaser 12", "Final Trailer",
  "Bande-annonce finale VF", "Season 2 Trailer", "Trailer 2024", "Trailer 21", "Teaser Officiel [VF]", "Official Teaser",
  "Featurette - Les coulisses", "Behind the Scenes", "Making-of", "Interview de l'équipe", "The Interview - Official Trailer",
  "Extrait : la poursuite", "Clip officiel", "Honest Trailers", "Bêtisier", "Scène coupée", "Scènes coupées", "Q&A",
  "Conférence de presse", "Générique", "Bande originale", "Fan-made trailer", "Concept Trailer", "Parodie", "Deleted Scene",
  "Truefrench", "French trailer", "Version française", "US Trailer", "Métropolis, bande annonce VF 1927",
  "Henry Mancini - Charade (Main Title) - B.O.F \"Charade\" (1963)", "ÉTÉ — Bande‑Annonce Nº 2", "Trailer officielle 4 VF",
  "Bande annonce officiel no 5", "trailer official n 6 ", "Résumé", "Review", "Trailer Reaction", "Lyrics",
];

const urlCases: ParityInput<{ url?: string }>[] = URLS.map((url, index) => ({ name: `adresse ${index + 1}`, input: url === undefined ? {} : { url } }));

interface KindInput { name?: string; type?: string; titles: string[] }
const TYPES = [undefined, "Trailer", "Teaser", "Clip", "Featurette", "teaser"];
const kindCases: ParityInput<KindInput>[] = [
  ...NAMES.flatMap((name, index) => TYPES.slice(0, index % 2 === 0 ? 3 : 6).map((type, rank) => ({
    name: `libellé ${index + 1} — type ${rank + 1}`,
    input: { ...(name === undefined ? {} : { name }), ...(type === undefined ? {} : { type }), titles: [] as string[] },
  }))),
  { name: "le nom du titre n'est pas un bonus", input: { name: "The Interview - Official Trailer", titles: ["The Interview", "L'Interview qui tue !"] } },
  { name: "le nom du titre, deux fois", input: { name: "Clip - Clip : le film", titles: ["Clip"] } },
  { name: "un titre vide ne retire rien", input: { name: "Making of", titles: ["", "  "] } },
  { name: "le titre retiré laisse un bonus", input: { name: "Review du film Review", type: "Trailer", titles: ["Le Film"] } },
];

interface FitInput { name?: string; tagged?: string; lang?: string }
const LANGS: Array<[string | undefined, string | undefined]> = [
  [undefined, "fr"], [undefined, "fr-FR"], [undefined, "en"], [undefined, undefined], [undefined, ""], [undefined, "de"],
  ["fr", "fr"], ["en", "fr"], ["fr-CA", "FR"], ["en", "en-US"], ["", "fr"],
];
const fitCases: ParityInput<FitInput>[] = NAMES.flatMap((name, index) => LANGS.slice(0, index % 3 === 0 ? LANGS.length : 4).map(([tagged, lang], rank) => ({
  name: `libellé ${index + 1} — langue ${rank + 1}`,
  input: { ...(name === undefined ? {} : { name }), ...(tagged === undefined ? {} : { tagged }), ...(lang === undefined ? {} : { lang }) },
})));

const nameCases: ParityInput<{ name?: string }>[] = NAMES.map((name, index) => ({ name: `libellé ${index + 1}`, input: name === undefined ? {} : { name } }));

describe("règles de liste des bandes-annonces — parité", () => {
  parityCases("discovery/trailerListYouTubeId.cases.json", urlCases, ({ url }) => parseYouTubeId(url));
  parityCases("discovery/trailerListKind.cases.json", kindCases, ({ name, type, titles }) => trailerKind({ Url: "", Name: name, type }, titles));
  parityCases("discovery/trailerListLangFit.cases.json", fitCases, ({ name, tagged, lang }) => trailerLangFit({ Url: "", Name: name, lang: tagged }, lang));
  parityCases("discovery/trailerListMarks.cases.json", nameCases, ({ name }) => ({ subtitled: hasSubtitleMark(name), ordinal: trailerOrdinal(name) }));
});
