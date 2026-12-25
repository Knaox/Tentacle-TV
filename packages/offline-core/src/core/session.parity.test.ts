/**
 * Parité du cache de session hors ligne avec le cœur Rust
 * (`core/crates/tentacle-core/src/offline/engine/session.rs`) : des écritures
 * et des effacements rejoués des deux côtés sur une base en mémoire, puis ce
 * que la page reçoit à différentes heures, écrit en JSON — mêmes noms, même
 * ordre, même échéance glissante.
 */
import { describe } from "vitest";
import { openInMemory } from "../node/nodeDatabase";
import { clear, get, SESSION_TTL_MS, set } from "./session";

import { parityCases } from "@tentacle-tv/core/parity";

type Step =
  | { op: "set"; userId: string; profileJson: string; policyJson: string | null; nowMs: number }
  | { op: "clear"; userId: string };
interface Read {
  userId: string;
  nowMs: number;
}

const USER = "u-123";
const write = (nowMs: number, profileJson = "{}", policyJson: string | null = null, userId = USER): Step => ({ op: "set", userId, profileJson, policyJson, nowMs });
const wipe = (userId = USER): Step => ({ op: "clear", userId });
const at = (nowMs: number, userId = USER): Read => ({ userId, nowMs });
const NOW = 1_794_500_000_000;

const SCENARIOS: Array<[string, Step[], Read[]]> = [
  ["sans entrée, rien à rendre", [], [at(1_000)]],
  ["écriture puis relecture, encore fraîche", [write(1_000, "{\"Name\":\"a\"}", "{\"p\":1}")], [at(2_000)]],
  ["à l'échéance, puis une milliseconde après", [write(1_000)], [at(1_000 + SESSION_TTL_MS), at(1_000 + SESSION_TTL_MS + 1), at(0), at(-5)]],
  ["l'échéance glisse à chaque écriture", [write(1_000), write(500_000)], [at(500_001), at(1_000 + SESSION_TTL_MS + 1), at(500_000 + SESSION_TTL_MS + 1)]],
  ["une écriture plus ancienne recule l'échéance", [write(500_000), write(1_000)], [at(2_000)]],
  ["sans droits, les droits connus restent", [write(1_000, "{}", "{\"droits\":true}"), write(2_000, "{\"maj\":1}")], [at(3_000)]],
  ["des droits nouveaux remplacent les anciens", [write(1_000, "{}", "{\"droits\":true}"), write(2_000, "{\"maj\":2}", "{\"droits\":false}")], [at(3_000)]],
  ["des droits vides ne sont pas « absents »", [write(1_000, "{}", "{\"droits\":true}"), write(2_000, "", "")], [at(3_000)]],
  ["jamais de droits", [write(1_000, "{\"Name\":\"a\"}"), write(2_000, "{\"Name\":\"b\"}")], [at(3_000)]],
  ["effacer, et les comptes restent cloisonnés", [write(1_000), write(1_000, "{\"Name\":\"b\"}", null, "autre"), wipe()], [at(1_500), at(1_500, "autre"), at(1_500, "inconnu")]],
  ["effacer ce qui n'existe pas", [wipe("inconnu"), write(1_000)], [at(1_500)]],
  ["effacé puis réécrit : les droits d'avant ne reviennent pas", [write(1_000, "{}", "{\"droits\":true}"), wipe(), write(2_000, "{\"maj\":1}")], [at(3_000)]],
  ["une heure d'aujourd'hui", [write(NOW, "{\"Name\":\"Zoé\",\"Id\":\"0123456789abcdef0123456789abcdef\"}", "{\"IsAdministrator\":false,\"EnableContentDownloading\":true}")], [at(NOW), at(NOW + SESSION_TTL_MS), at(NOW + SESSION_TTL_MS + 1)]],
  ["un profil qui n'est pas du JSON reste un texte", [write(1_000, "pas du json \"x\" \\ é😀\n", "null")], [at(2_000)]],
  ["des identifiants de compte proches", [write(1_000, "{\"n\":1}", null, "u"), write(2_000, "{\"n\":2}", null, "U"), write(3_000, "{\"n\":3}", null, "u ")], [at(4_000, "u"), at(4_000, "U"), at(4_000, "u "), at(4_000, "")]],
];

describe("cache de session hors ligne — parité", () => {
  parityCases("offline/engine.session.cases.json", SCENARIOS.map(([name, steps, reads]) => ({ name, input: { steps, reads } })), ({ steps, reads }) => {
    const db = openInMemory();
    for (const step of steps) {
      if (step.op === "clear") clear(db, step.userId);
      else set(db, step.userId, step.profileJson, step.policyJson, step.nowMs);
    }
    return reads.map(({ userId, nowMs }) => JSON.stringify(get(db, userId, nowMs)));
  });
});
