/**
 * Parité du classement des erreurs d'AVPlayer avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/recovery/player_errors.rs`) : les
 * codes portés par l'erreur ou dits dans son texte, le marqueur, le budget de
 * tentatives — cas communs `core/parity/playback/`.
 */
import { describe } from "vitest";
import { AUDIO_TRANSIENT_ERROR, audioRetryDelay, classifyAvPlayerError, isAudioTransientError } from "./playerErrors";

import { parityCases } from "@tentacle-tv/core/parity";

interface Input {
  /** Absent : l'erreur ne porte pas de code. */
  code?: number;
  text: string;
  loopback: boolean;
  attempt: number;
}

const CODES: Array<number | undefined> = [undefined, -66681, -66680, -66671, -66665, -11819, -11828, -11800, -11868, -16170, -1004, 0, 66681, -66681.5];
const TEXTS = [
  "",
  "The operation couldn’t be completed. (CoreMediaErrorDomain error -66681.)",
  "The operation could not be completed — An unknown error occurred (-66681)",
  "An unknown error occurred (-12860)",
  "Cannot Open",
  "cannot  open",
  "Could not connect to the server.",
  "port 66681 refused",
  "unsupported CODEC",
  "Failed to Decode frame",
  "The file FORMAT is not recognised",
  "-666810 n'est pas un code, -6668 non plus un code connu",
  "deux codes : -1004 puis -11819.",
  "-66681a collé à une lettre, -66680_ à un tiret bas",
  "-66671é suivi d'un accent",
  "x-66665",
  "--11819",
  "-1234567 (sept chiffres) et -123 (trois)",
  `${AUDIO_TRANSIENT_ERROR} code=-66681`,
  `prefix ${AUDIO_TRANSIENT_ERROR}`,
  "audio_transient",
  "PRISM_MASTER_REJECTED",
  "informat",
  "DÉCODE",
];
const ATTEMPTS = [0, 1, 2, 3, -1, 0.5, 2.5, 100];

const INPUTS: Array<{ name: string; input: Input }> = [];
CODES.forEach((code, codeIndex) => {
  TEXTS.forEach((text, textIndex) => {
    const index = INPUTS.length;
    // Chaque code face à chaque texte ; le bouclage alterne, puis s'inverse d'un code à l'autre.
    const input: Input = { text, loopback: (codeIndex + textIndex) % 2 === 0, attempt: ATTEMPTS[index % ATTEMPTS.length] };
    if (code !== undefined) input.code = code;
    INPUTS.push({ name: `code ${code} · ${JSON.stringify(text)} · ${input.loopback ? "bouclage" : "distant"}`, input });
  });
});

describe("erreurs d'AVPlayer — parité", () => {
  parityCases("playback/recovery.playerErrors.cases.json", INPUTS, (input) => ({
    kind: classifyAvPlayerError({ code: input.code, text: input.text, loopback: input.loopback }),
    transient: isAudioTransientError(input.text),
    // Un rang qui n'est pas un entier lit une case absente (`undefined`) : mis à plat en `null`.
    delay: audioRetryDelay(input.attempt) ?? null,
  }));
});
