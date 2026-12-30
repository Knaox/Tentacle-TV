import { describeTrack, languageName, normalizeLanguageCode, type MediaStream } from "@tentacle-tv/shared";

/** Le `t` de l'app : les mots sont ceux des espaces `player` et `preferences`. */
type Translate = (key: string, options?: Record<string, unknown>) => string;

/**
 * Une piste, dite comme on la choisit : la langue et sa version (« Français
 * VFF »), ce qu'elle a de particulier (« Français, forcés »), et ce qu'on
 * entend (« Dolby Atmos », « 5.1 »). Pas de codec, pas de code : Jellyfin les
 * écrit dans `DisplayTitle` (« ENG VO : DDP 5.1 - Dolby Digital+ »), et
 * personne ne choisit là-dessus. Deux pistes que ces mots confondraient disent
 * leur format, s'il suffit à les distinguer (« SRT », « PGS ») ; sinon, tout ce
 * que le fichier en dit.
 */

export interface TrackSource {
  index: number;
  /** Le libellé de Jellyfin (`DisplayTitle`, et le codec s'il manque). */
  label: string;
  stream?: MediaStream;
}

export interface TrackName {
  label: string;
  detail?: string;
}

/** Les mots d'un titre de piste, sans les confondre avec un morceau de mot. */
const VERSION = /\b(VFF|VFQ|VFI|VF2|VOF)\b/i;
const QUEBEC = /\b(canad|qu[ée]b)/i;
const DESCRIBED = /audio.?desc|\bAD\b/i;
const COMMENTARY = /comment/i;
const FORCED = /forc/i;
const HEARING = /\bSDH\b|\bCC\b|malentend|hearing/i;

const wordsOf = (stream: MediaStream) => `${stream.Title ?? ""} ${stream.DisplayTitle ?? ""}`;
const isFrench = (code: string | undefined) => /^(fr|fra|fre)\b/i.test(code ?? "");

/**
 * Le nom d'une langue dans celle de l'app. Hermes n'a pas
 * `Intl.DisplayNames` : les langues proposées aux préférences sont déjà
 * traduites, sous leur code à deux lettres ; les autres gardent leur code.
 */
export function trackLanguage(code: string, t: Translate, locale: string): string {
  const short = normalizeLanguageCode(code)?.slice(0, 2);
  const fallback = languageName(code, locale);
  if (!short) return fallback;
  // Aux préférences, l'anglais s'écrit « English », comme chez lui.
  if (short === "en") return t("player:tv.english");
  return t(`preferences:lang${short.charAt(0).toUpperCase()}${short.slice(1)}`, { defaultValue: fallback });
}

/** « Français VFF » : la version, quand le fichier la dit. */
function versionOf(stream: MediaStream): string | null {
  const words = wordsOf(stream);
  const found = VERSION.exec(words);
  if (found) return found[1].toUpperCase();
  return isFrench(stream.Language) && QUEBEC.test(words) ? "VFQ" : null;
}

/** Ce qu'on entend : l'Atmos, sinon le nombre de canaux. */
function soundOf(stream: MediaStream, t: Translate): string | undefined {
  if (/atmos/i.test(`${wordsOf(stream)} ${stream.Profile ?? ""}`)) return "Dolby Atmos";
  const channels = stream.Channels ?? 0;
  if (channels >= 8) return "7.1";
  if (channels >= 6) return "5.1";
  if (channels === 2) return t("player:tv.stereo");
  return channels === 1 ? t("player:tv.mono") : undefined;
}

function nameOf({ stream, label }: TrackSource, t: Translate, locale: string): TrackName {
  if (!stream?.Language) return { label: stream?.Title || describeTrack(label, wordsFor(t)).title };
  const language = trackLanguage(stream.Language, t, locale);
  const words = wordsOf(stream);
  if (stream.Type === "Audio") {
    const detail = soundOf(stream, t);
    if (DESCRIBED.test(words)) return { label: t("player:tv.trackDescribed", { language }), detail };
    if (COMMENTARY.test(words)) return { label: t("player:tv.trackCommentary", { language }), detail };
    const version = versionOf(stream);
    return { label: version ? t("player:tv.trackVersion", { language, version }) : language, detail };
  }
  if (stream.IsForced || FORCED.test(words)) return { label: t("player:tv.trackForced", { language }) };
  if (HEARING.test(words)) return { label: t("player:tv.trackHearing", { language }) };
  return { label: language };
}

const wordsFor = (t: Translate) => ({
  default: t("player:panels.trackDefault"), forced: t("player:panels.trackForced"), external: t("player:panels.trackExternal"),
});

/** Le format d'une piste, en clair : « SRT », « Dolby Digital ». */
const formatOf = ({ stream }: TrackSource, t: Translate) => (stream?.Codec ? describeTrack(`- - ${stream.Codec.toUpperCase()}`, wordsFor(t)).detail : undefined);

/** Les noms d'une liste de pistes, dans l'ordre : jamais deux lignes identiques. */
export function trackNames(tracks: readonly TrackSource[], t: Translate, locale: string): TrackName[] {
  const names = tracks.map((track) => nameOf(track, t, locale));
  const keyOf = (name: TrackName) => `${name.label}\n${name.detail ?? ""}`;
  const twins = new Map<string, number[]>();
  names.forEach((name, i) => twins.set(keyOf(name), [...(twins.get(keyOf(name)) ?? []), i]));
  return names.map((name, i) => {
    const same = twins.get(keyOf(name)) ?? [];
    if (same.length < 2) return name;
    const formats = same.map((at) => formatOf(tracks[at], t));
    if (new Set(formats).size === same.length) {
      return { label: name.label, detail: [name.detail, formatOf(tracks[i], t)].filter(Boolean).join(" · ") };
    }
    const own = describeTrack(tracks[i].label, wordsFor(t));
    const words = [own.title === name.label ? undefined : own.title, own.detail].filter(Boolean).join(" · ");
    return { label: name.label, detail: words || name.detail };
  });
}
