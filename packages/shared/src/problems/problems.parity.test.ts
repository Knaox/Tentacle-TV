/**
 * Parité des ÉCHECS PAR CAUSE avec le cœur Rust (`core/crates/tentacle-core/src/playback/problems/`) :
 * la cause d'un échec brut, le message d'une cause dans un contexte (gestes possibles, gravité, forme,
 * code du support), le code relu, les détails et leurs jetons masqués, et la part pure des sondes —
 * cas communs `core/parity/playback/problems.*.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { classifyProblem, kindFromText, type FailureKind, type FailureMarker, type FailureTarget, type RawProblem, type Reachability } from "./classifyProblem";
import { describeProblem, type DescribeProblemInput } from "./describeProblem";
import { firstPlaylistEntry, resolvePlaylistEntry, shouldProbeSource, shouldProbeStream, withProbes, type StreamProbe } from "./diagnose";
import { CAUSES } from "./problemCatalog";
import { problemDetails, redactSecrets, type ProblemFacts } from "./problemDetails";
import { parseProblemCode, problemCode } from "./problemPresentation";
import type { ProblemAvailability, ProblemCause, ProblemContext } from "./problemTypes";

const at = <T>(list: readonly T[], index: number): T => list[index % list.length];

// ── La cause ──────────────────────────────────────────────────────────────

const STATUSES: Array<number | undefined> = [undefined, 401, 403, 404, 408, 410, 429, 500, 502, 503, 504, 599, 600, 0, -1, 502.5];
const TARGETS: Array<FailureTarget | undefined> = [undefined, "tentacle", "health", "jellyfin", "stream", "extension", "relayed"];
const KINDS: Array<FailureKind | undefined> = [undefined, "network", "timeout", "tls", "cleartext", "decode", "notFound", "engine", "aborted"];
const MARKERS: Array<FailureMarker | undefined> = [undefined, undefined, "startTimeout", "seekTimeout", "engineFailed", "subtitleBurn", "bandwidth", "noMediaSource"];
const REACH: Array<Reachability | undefined> = [undefined, "ok", "backend", "jellyfin", "network", "timeout"];
const CODES: Array<string | undefined> = [undefined, undefined, "NotAllowed", "NoCompatibleStream", "RateLimitExceeded", "", "Autre"];
const MESSAGES: Array<string | undefined> = [
  undefined, "", "Failed to fetch", "Network request failed", "The request timed out.", "Délai dépassé", "DÉLAI DÉPASSÉ",
  "SSL handshake failed", "CERT_HAS_EXPIRED", "Cleartext HTTP traffic not permitted", "ENOENT: no such file or directory",
  "socket hang up", "ſsl inconnu", "Time Out", "getaddrinfo ENOTFOUND h", "rien de connu", "App Transport Security",
];
const NAMES: Array<string | undefined> = [undefined, undefined, "TypeError", "AbortError", "TimeoutError"];
const FLAGS: Array<boolean | undefined> = [undefined, true, false];

const RAWS: ParityInput<RawProblem>[] = [];
/**
 * Deux populations : la première mêle tout (statuts, constats, refus, verdicts de Jellyfin) ; la
 * seconde n'a ni statut ni constat décisif, pour atteindre les sondes, la nature et le message.
 */
for (let i = 0; i < 960; i++) {
  const raw: RawProblem = {};
  const set = <K extends keyof RawProblem>(key: K, value: RawProblem[K] | undefined) => { if (value !== undefined) raw[key] = value; };
  const decisive = i < 480;
  if (decisive) {
    set("status", at(STATUSES, i));
    set("marker", at(MARKERS, Math.floor(i / 7)));
    set("jellyfinErrorCode", at(CODES, Math.floor(i / 17)));
    set("refusal", i % 19 === 0 ? "playback_not_allowed" : i % 23 === 0 ? "conversion_not_allowed" : undefined);
    set("deviceOffline", i % 37 === 0 ? true : undefined);
  } else {
    set("marker", i % 5 === 0 ? "startTimeout" : i % 7 === 0 ? "seekTimeout" : undefined);
    set("status", i % 11 === 0 ? 0 : undefined);
  }
  set("target", at(TARGETS, Math.floor(i / 3)));
  set("kind", at(KINDS, Math.floor(i / 5)));
  set("message", at(MESSAGES, Math.floor(i / 2)));
  set("name", at(NAMES, Math.floor(i / 11)));
  set("reachability", at(REACH, Math.floor(i / 13)));
  set("local", i % 29 === 0 ? true : at(FLAGS, Math.floor(i / 31)) === false ? false : undefined);
  set("started", at(FLAGS, i));
  set("transcoding", at(FLAGS, Math.floor(i / 4)));
  set("burningSubtitles", at(FLAGS, Math.floor(i / 9)));
  set("transcodeAllowed", at(FLAGS, Math.floor(i / 6)));
  set("streamAnswered", at(FLAGS, Math.floor(i / 8)));
  set("sourceMissing", i % 41 === 0 ? true : undefined);
  RAWS.push({ name: `échec brut ${i} · ${raw.status ?? "-"} ${raw.target ?? "-"} ${raw.kind ?? "-"} ${raw.marker ?? "-"}`, input: raw });
}

/** Les chemins rares, choisis à la main. */
const RARE_RAWS: RawProblem[] = [
  { status: 500, target: "stream", transcoding: true }, { status: 404, target: "stream", transcoding: true, burningSubtitles: false },
  { status: 404, target: "stream", transcoding: true, burningSubtitles: true }, { streamAnswered: true, transcoding: true },
  { kind: "engine" }, { kind: "aborted" }, { status: 404, target: "extension" }, { status: 404, target: "health" }, { status: 408 },
  { kind: "decode", transcodeAllowed: false }, { streamAnswered: true, kind: "decode", transcodeAllowed: false },
  { streamAnswered: true, kind: "tls" }, { kind: "notFound", target: "stream" }, { kind: "notFound", target: "extension" },
  { local: true, kind: "decode" }, { target: "relayed", status: 404 }, { target: "relayed", kind: "network" },
  { marker: "startTimeout", streamAnswered: true, transcoding: true }, { message: "net::ERR_CONNECTION_REFUSED connection refused" },
  { status: 429, target: "tentacle" }, { status: 503, target: "health" }, { kind: "network", reachability: "ok", target: "jellyfin" },
  { kind: "network", reachability: "ok", target: "stream" }, { reachability: "timeout", started: true }, {},
];
RARE_RAWS.forEach((raw, i) => RAWS.push({ name: `échec rare ${i} · ${JSON.stringify(raw)}`, input: raw }));

// ── Le message ────────────────────────────────────────────────────────────

const CONTEXTS: ProblemContext[] = [
  "playbackStart", "playbackStopped", "offlinePlayback", "page", "connect", "signIn", "pairing", "action", "extension",
  "watchTogether", "offlineTransfer", "notifications", "cast", "pictureInPicture", "profile", "screen",
];
const AVAILABILITIES: Array<ProblemAvailability | undefined> = [
  undefined, {}, { canRetry: false, canGoBack: false },
  { canLowerQuality: true, hasOtherVersion: true, subtitlesActive: true },
  { canPlayOnline: true, hasOfflineLibrary: true, canOpenSettings: true, canRejoin: true, canSwitchProfile: true },
  {
    canRetry: true, canLowerQuality: true, hasOtherVersion: true, subtitlesActive: true, canPlayOnline: true, hasOfflineLibrary: true,
    canGoBack: true, canOpenSettings: true, canRejoin: true, canSwitchProfile: true,
  },
];
const VALUES: Array<Record<string, string | number> | undefined> = [undefined, { measured: 3.2, needed: 8 }, { measured: 1 }, { measured: "2,5", needed: "8" }];
const ALL_CAUSES = Object.keys(CAUSES) as ProblemCause[];
const DESCRIBES: ParityInput<DescribeProblemInput>[] = [];
ALL_CAUSES.forEach((cause, c) => {
  for (let k = 0; k < 4; k++) {
    const i = c * 4 + k;
    const input: DescribeProblemInput = { cause, context: at(CONTEXTS, c + k * 5) };
    const availability = at(AVAILABILITIES, i);
    const values = cause === "bandwidthTooLow" ? at(VALUES, k) : at(VALUES, i % 7 === 0 ? 1 : 0);
    if (availability !== undefined) input.availability = availability;
    if (values !== undefined) input.values = values;
    if (i % 11 === 0) input.presentation = "banner";
    if (i % 13 === 0) input.details = [{ key: "errors:detailHttp", values: { status: 404 } }];
    DESCRIBES.push({ name: `message ${i} · ${cause} dans ${input.context}`, input });
  }
});

const CODES_READ = [
  "playbackStart/transcodeFailed", "page/unknown", "transcodeFailed", "foo/bar", "playbackStop/decodeFailed", "a/b/c", "/decodeFailed",
  "connect/", "", "toString", "constructor/__proto__", "PlaybackStart/DecodeFailed", "watchTogether/wtDesync", "screen/renderCrash/extra",
  "offlinePlayback/offlineFileMissing", "pictureInPicture/pipUnavailable", "decodeFailed ", "cast/castLost",
];

// ── Les détails ───────────────────────────────────────────────────────────

const LONG = "x".repeat(320);
const FACTS: ProblemFacts[] = [
  {},
  { status: 404, engine: "mpv", code: "-1009", message: "HTTP error 404 Not Found", stream: "direct", app: "Tentacle desktop 1.50.0" },
  { status: 0, sourceStatus: 404, jellyfinErrorCode: "NoCompatibleStream", request: "POST /Items/1/PlaybackInfo?api_key=abc", stream: "transcode" },
  { code: 2001 }, { code: "" }, { code: 0 }, { code: -1.5 }, { engine: "", app: "", jellyfinErrorCode: "", request: "", message: "" },
  { message: "  GET  https://h/v.m3u8?api_key=SECRET&x=1\n\tAuthorization: Bearer abc.def  ", stream: "local" },
  // Une coupe AU MILIEU d'un emoji laisse en JavaScript une demi-paire, qu'un texte Rust ne porte
  // pas (`utf16_prefix`) : l'emoji est ici entier avant la coupe.
  { message: LONG }, { message: `${"é".repeat(299)}à` }, { message: `${"y".repeat(295)}😀 et la suite qui dépasse` },
  { request: "GET /Videos/1/stream?DeviceId=d&PlaySessionId=p&static=true", status: 503.5, sourceStatus: 410 },
];

const REDACTS = [
  "GET /Videos/1/stream?api_key=abc123&Static=true", "https://h/master.m3u8?DeviceId=d1&PlaySessionId=p2&ApiKey=k3",
  "X-Emby-Token: secret", "Authorization: Bearer eyJhbGciOi.abc.def", 'MediaBrowser Client="Tentacle", Token="s3cr3t"',
  "Bearer abc.def", "?token=&x=1", "?TOKEN=abc#frag", "&access_token=a b", "x-emby-token=abc", "Authorization=Basic dXNlcjpwYXNz",
  "authorization: Bearer", "authorization: Bearer ,x", 'Authorization: "quoted value", next', 'Authorization: "unterminated value',
  'X-Emby-Authorization: MediaBrowser Client="x", Token="y"', "myauthorization: x", "éauthorization: x", "Bearer\tabc", "xBearer abc",
  "Bearer  ", "bearer abc/def+ghi=;", 'Token="no close', 'token=""', "", "rien à masquer", "?api_key=é€ suite", "a&deviceid=x'y",
  "Authorization : Basic", "Authorization :Basic  abc;d", "X-MediaBrowser-Token=abc,def", "api_key=abc", "?api-key=1&apikey=2&playsessionid=3",
  "Authorization:\u00a0Bearer\u00a0zz", "url?token=a&token=b&Token=\"c\"",
];

// ── Les sondes ────────────────────────────────────────────────────────────

interface ProbesInput { raw: RawProblem; reachability: Reachability | null; stream: StreamProbe | null; source: StreamProbe | null }
const PROBE_RAWS: RawProblem[] = [
  {}, { local: true }, { marker: "engineFailed" }, { status: 403 }, { status: 403, refusal: "playback_not_allowed" }, { status: 500 },
  { status: 0, kind: "network" }, { kind: "timeout" }, { kind: "notFound" }, { kind: "decode" }, { kind: "tls" }, { status: 401 },
  { status: 404, target: "jellyfin", kind: "network" },
];
const STREAM_PROBES: Array<StreamProbe | null> = [
  null, {}, { status: 404 }, { status: 403, refusal: "conversion_not_allowed" }, { answered: true }, { kind: "timeout" }, { kind: "network" },
  { status: 500, answered: true }, { refusal: "playback_not_allowed", answered: true },
];
const SOURCE_PROBES: Array<StreamProbe | null> = [null, { status: 404 }, { status: 410 }, { status: 200 }, { answered: true }];
const PROBES: ParityInput<ProbesInput>[] = [];
for (let i = 0; i < 2 * PROBE_RAWS.length * STREAM_PROBES.length; i++) {
  const input: ProbesInput = {
    raw: at(PROBE_RAWS, i), reachability: at([null, ...REACH.filter((r): r is Reachability => r !== undefined)], Math.floor(i / 3)),
    stream: at(STREAM_PROBES, Math.floor(i / PROBE_RAWS.length)), source: at(SOURCE_PROBES, Math.floor(i / 2)),
  };
  PROBES.push({ name: `sondes ${i} · ${input.reachability ?? "-"}`, input });
}

interface PlaylistInput { entry: string; base: string; playlist: string }
const ENTRIES = ["https://cdn/x.ts", "HTTP://cdn/x.ts", "//cdn/y.ts", "/abs/z.ts", "rel/w.ts", "seg.ts?x=1", "c:relatif", "+bad://h/x"];
const BASES = [
  "https://h:8096/videos/1/master.m3u8?api_key=a", "http://h/a/b/main.m3u8#frag", "https://h", "pas une adresse", "https://h?x=/y/z",
  "file:///c/d.m3u8", "hls+s://h/p/q.m3u8",
];
const PLAYLISTS = [
  "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=1\nmain.m3u8\n", "#EXTM3U\r\n\r\n  #c\r\n  seg0.ts  \r\n", "", "#EXTM3U\n#fin", "\n\n/abs/seg.ts",
  "\u00a0https://cdn/x.ts\u00a0",
];
const PLAYLIST_CASES: ParityInput<PlaylistInput>[] = [];
for (let i = 0; i < ENTRIES.length * BASES.length; i++) {
  const input = { entry: at(ENTRIES, i), base: at(BASES, Math.floor(i / ENTRIES.length)), playlist: at(PLAYLISTS, i) };
  PLAYLIST_CASES.push({ name: `liste ${i} · ${input.entry} depuis ${input.base}`, input });
}

describe("échecs par cause — parité", () => {
  parityCases("playback/problems.classify.cases.json", RAWS, (raw) => ({
    kind: kindFromText(raw.message, raw.name) ?? null,
    cause: classifyProblem(raw),
  }));
  parityCases("playback/problems.describe.cases.json", DESCRIBES, (input) => describeProblem(input));
  parityCases("playback/problems.code.cases.json", CODES_READ.map((code) => ({ name: `code « ${code} »`, input: code })), (code) => {
    const { context, cause } = parseProblemCode(code);
    return { context, cause, code: problemCode(context, cause) };
  });
  parityCases("playback/problems.details.cases.json", FACTS.map((facts, i) => ({ name: `faits ${i}`, input: facts })), problemDetails);
  parityCases("playback/problems.redact.cases.json", REDACTS.map((text) => ({ name: `masquer « ${text} »`, input: text })), redactSecrets);
  parityCases("playback/problems.probes.cases.json", PROBES, (input) => ({
    shouldProbeStream: shouldProbeStream(input.raw),
    shouldProbeSource: shouldProbeSource(input.raw),
    probed: withProbes(input.raw, input.reachability, input.stream, input.source),
  }));
  parityCases("playback/problems.playlist.cases.json", PLAYLIST_CASES, (input) => ({
    resolved: resolvePlaylistEntry(input.entry, input.base),
    first: firstPlaylistEntry(input.playlist, input.base),
  }));
});
