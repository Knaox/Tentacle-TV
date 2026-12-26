/**
 * Parité des erreurs des lecteurs d'un téléphone avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/engine_errors.rs`) :
 * `mpvFailure` par son message, `nativeVideoFailure` par l'objet que rend
 * react-native-video — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { mpvFailure, nativeVideoFailure } from "./engineErrors";

type Input = { mpv: string } | { video: unknown };

const MPV = [
  "", "loading failed", "unrecognized file format", "nothing to play", "no audio or video data played", "unsupported",
  "unsupportedX", "could not decode frame", "Codec hevc", "audio output initialization failed", "rendu impossible",
  "VO_INIT failed", "HTTP error 503 Service Unavailable", "HTTP 404", "http:  500", "HTTP4045", "XHTTP 404",
  "Response code: 403", "Response code:401x", "403 Forbidden", "403  not found", "503 fois", "Failed to connect to jf",
  "connection timed out", "certificate verify failed", "cleartext not permitted", "file not found", "délai dépassé",
];
const AV: unknown[] = [
  { error: { code: -1009, domain: "NSURLErrorDomain", localizedDescription: "The Internet connection appears to be offline." } },
  { error: { code: -1001, domain: "NSURLErrorDomain", localizedDescription: "The request timed out." } },
  { error: { code: -1022, domain: "NSURLErrorDomain" } },
  { error: { code: -1100, domain: "NSURLErrorDomain" } },
  { error: { code: -1202, domain: "NSURLErrorDomain", localizedDescription: "The certificate for this server is invalid." } },
  { error: { code: -11800, domain: "AVFoundationErrorDomain", localizedDescription: "The operation could not be completed", localizedFailureReason: "An unknown error occurred (-12938)" } },
  { error: { code: -11800, domain: "AVFoundationErrorDomain", localizedFailureReason: "An unknown error occurred (-16172)" } },
  { error: { code: -12889, domain: "CoreMediaErrorDomain", localizedDescription: "No response for map in 10s" } },
  { error: { code: -12660, domain: "CoreMediaErrorDomain", localizedDescription: "HTTP 403: Forbidden" } },
  { error: { code: -11828, domain: "AVFoundationErrorDomain", localizedDescription: "Cannot Open", localizedFailureReason: "This media format is not supported." } },
  { error: { code: 0, localizedDescription: "" } },
  { error: { error: "loading failed" } },
  { error: "texte nu" }, { code: -1003 }, {}, null, "rien",
];
const EXO: unknown[] = [
  { error: { errorCode: "22004", errorString: "ExoPlaybackException: ERROR_CODE_IO_BAD_HTTP_STATUS", errorException: "Response code: 404" } },
  { error: { errorCode: "22001", errorString: "ERROR_CODE_IO_NETWORK_CONNECTION_FAILED" } },
  { error: { errorCode: "22002", errorString: "ERROR_CODE_IO_NETWORK_CONNECTION_TIMEOUT" } },
  { error: { errorCode: "22005", errorString: "ERROR_CODE_IO_FILE_NOT_FOUND" } },
  { error: { errorCode: "24003", errorString: "ERROR_CODE_DECODING_FAILED" } },
  { error: { errorCode: "23001", errorString: "ERROR_CODE_PARSING_CONTAINER_MALFORMED" } },
  { error: { errorCode: "4003" } }, { error: { errorCode: "25001" } }, { error: { errorCode: "abc" } }, { error: { errorCode: "" } },
  { error: { errorString: "ERROR_CODE_TIMEOUT" } }, { error: { errorString: "ERROR_CODE_IO_CLEARTEXT_NOT_PERMITTED" } },
  { error: { errorString: "ERROR_CODE_AUDIO_TRACK_INIT_FAILED", errorException: "AudioTrack init failed" } },
  { errorString: "Unable to resolve host", errorException: "java.net.UnknownHostException" },
  { errorCode: "1003", errorString: "" },
];

const inputs: ParityInput<Input>[] = [
  ...MPV.map((mpv, n) => ({ name: `mpv ${n} : ${mpv}`, input: { mpv } })),
  ...AV.map((video, n) => ({ name: `AVPlayer ${n}`, input: { video } })),
  ...EXO.map((video, n) => ({ name: `ExoPlayer ${n}`, input: { video } })),
];

describe("les erreurs des lecteurs", () => {
  parityCases("playback/recovery.engineErrors.cases.json", inputs, (input) =>
    "mpv" in input ? mpvFailure(input.mpv) : nativeVideoFailure(input.video));
});
