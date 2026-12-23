/**
 * Parité du seau à jetons du chat avec le cœur Rust
 * (`core/crates/tentacle-core/src/watch_together/chat_rate.rs`) — cas communs
 * `core/parity/watch_together/chat_rate.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { WT_CHAT_RATES, takeWtRateToken, type WtChatRateKind, type WtRateBucket } from "./watchTogetherChat";

const T = 1_794_000_000_000;
const burst = (count: number, everyMs: number, from = T) => Array.from({ length: count }, (_, i) => from + i * everyMs);

const INPUTS: ParityInput<{ kind: WtChatRateKind; at: number[] }>[] = [
  { name: "messages : douze d'un coup", input: { kind: "message", at: burst(12, 0) } },
  { name: "messages : un toutes les 400 ms", input: { kind: "message", at: burst(30, 400) } },
  { name: "messages : rafale, silence, rafale", input: { kind: "message", at: [...burst(11, 10), ...burst(4, 10, T + 3_000)] } },
  { name: "réactions : vingt-cinq en 250 ms", input: { kind: "reaction", at: burst(25, 10) } },
  { name: "réactions : une toutes les 120 ms", input: { kind: "reaction", at: burst(40, 120) } },
  { name: "réactions : une toutes les 90 ms (au-delà du rythme soutenu)", input: { kind: "reaction", at: burst(60, 90) } },
  { name: "GIF : huit d'affilée puis un par seconde", input: { kind: "gif", at: [...burst(8, 50), ...burst(4, 1_000, T + 1_500)] } },
  { name: "GIF : un toutes les 999 ms", input: { kind: "gif", at: burst(12, 999) } },
  { name: "en train d'écrire : redit toutes les 2 s", input: { kind: "typing", at: burst(8, 2_000) } },
  { name: "en train d'écrire : cinq en 100 ms", input: { kind: "typing", at: burst(5, 25) } },
  { name: "horloge qui recule entre deux envois", input: { kind: "message", at: [T, T - 5_000, T - 4_000, T + 1] } },
  { name: "un seul envoi", input: { kind: "gif", at: [T] } },
];

describe("débit du chat — parité", () => {
  parityCases("watch_together/chat_rate.cases.json", INPUTS, ({ kind, at }) => {
    let bucket: WtRateBucket | undefined;
    return at.map((now) => {
      const step = takeWtRateToken(bucket, WT_CHAT_RATES[kind], now);
      bucket = step.bucket;
      return step;
    });
  });
});
