/**
 * Parité du verdict d'une sonde de Jellyfin avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/health/probe.rs`) : intention
 * `library.jellyfinProbe` — avec un corps, `/System/Info/Public` ; sans, la
 * deuxième preuve (l'appel authentifié).
 */
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { describe } from "vitest";
import { classifyAuthProbe, classifyProbe } from "./jellyfinHealthProbe";


const BODIES = [
  '{"Id":"abc","Version":"10.11.0"}', '{"Id":""}', '{"Version":"10.11.0"}', '{"Id":42}', '{"Id":null}', "null", "[]", '"abc"', "3",
  "", "pas du JSON", '{"Id":"abc"', ' {"Id":"abc"} ',
];
const STATUSES = [200, 204, 299, 199, 300, 301, 401, 403, 404, 500, 502, 503, 0];

const CASES: ParityInput<{ status: number; body: string | null }>[] = [
  ...[200, 503, 404].flatMap((status) => BODIES.map((body) => ({ name: `public ${status}, corps ${JSON.stringify(body)}`, input: { status, body } }))),
  ...STATUSES.map((status) => ({ name: `public ${status}, serveur prêt`, input: { status, body: BODIES[0] } })),
  ...STATUSES.map((status) => ({ name: `authentifié ${status}`, input: { status, body: null } })),
];

describe("sonde de Jellyfin — parité", () => {
  parityCases("library/jellyfin-probe.cases.json", CASES, ({ status, body }) =>
    body === null ? classifyAuthProbe(status) : classifyProbe(status, body),
  );
});
