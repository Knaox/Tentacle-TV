import { beforeEach, describe, expect, it, vi } from "vitest";

const asked = vi.hoisted(() => ({ intents: [] as unknown[], answer: null as unknown, recorded: [] as unknown[] }));
vi.mock("@/session/engineSession", () => ({ askSession: async (intent: unknown) => { asked.intents.push(intent); return asked.answer; } }));
vi.mock("@/problems/problemJournalStore", () => ({ recordProblem: (model: unknown) => asked.recorded.push(model) }));

import { EngineRefusal, SignInFailure } from "../signInFailure";
import { addressFailureText, failureText, hostOf } from "./entryWords";

/** La clé, et ses valeurs : ce que l'écran traduirait. */
const t = (key: string, values?: Record<string, string | number>): string => (values && Object.keys(values).length ? `${key} ${JSON.stringify(values)}` : key);

beforeEach(() => { asked.intents = []; asked.recorded = []; });

describe("un refus, en mots", () => {
  it("dit au moteur ce que le serveur a répondu, et le met en phrases ; le problème va au journal", async () => {
    const problem = { code: "signIn/accountMaxSessions" };
    asked.answer = { ok: true, data: { lines: [{ key: "errors:reasonAccountMaxSessions", values: { count: 2 } }, { key: "errors:hint", values: {} }], problem } };
    const refusal = { code: "account_max_sessions", message: "", maxSessions: 2 };
    expect(await failureText(new SignInFailure(403, refusal), "server", t)).toBe('errors:reasonAccountMaxSessions {"count":2} errors:hint');
    expect(asked.intents).toEqual([{ domain: "connect", type: "failureWords", failure: { status: 403, refusal }, place: "server" }]);
    expect(asked.recorded).toEqual([problem]);
  });

  it("un refus du moteur garde son code ; une phrase de l'entrée ne va pas au journal", async () => {
    asked.answer = { ok: true, data: { lines: [{ key: "auth:jellyfinUnavailable", values: {} }], problem: null } };
    expect(await failureText(new EngineRefusal("timeout"), "jellyfin", t)).toBe("auth:jellyfinUnavailable");
    expect(asked.intents[0]).toMatchObject({ failure: { code: "timeout" } });
    expect(asked.recorded).toEqual([]);
  });

  it("sans moteur, l'écran dit encore quelque chose", async () => {
    asked.answer = { ok: false, code: "no_core" };
    expect(await failureText(new EngineRefusal("no_core"), "server", t)).toBe("errors:reasonServerUnreachable");
  });
});

it("une adresse qui n'a rien donné : les phrases du moteur, à la suite", () => {
  const words = [{ key: "errors:reasonCertificate", values: {} }, { key: "errors:hintCertificate", values: {} }];
  expect(addressFailureText({ words }, t)).toBe("errors:reasonCertificate errors:hintCertificate");
});

it("l'hôte d'une adresse, sans son protocole ni son chemin", () => {
  expect([hostOf("https://tv.maison.fr/jellyfin"), hostOf("http://192.168.1.20:8096"), hostOf("maison")]).toEqual(["tv.maison.fr", "192.168.1.20:8096", "maison"]);
});
