import { describe, expect, it } from "vitest";
import { ENGINE_OWN_KEYS, ENGINE_SESSION_KEYS, engineKeysFor } from "./engineKeys";

const kept = (values: Record<string, string>) => ({ getItem: (key: string) => values[key] ?? null });
const opens = (values: Record<string, string>) => ENGINE_SESSION_KEYS.every((key) => engineKeysFor(kept(values)).includes(key));
const DIRECT = JSON.stringify({ baseUrl: "http://salon:8096", deviceId: "d1" });

describe("ce que le moteur peut écrire", () => {
  it("jumelée à un serveur Tentacle : jamais la session, le TypeScript la tient", () => {
    const paired = { tentacle_token: "jeton-factice", tentacle_server_url: "http://maison" };
    expect(opens(paired)).toBe(false);
    expect(engineKeysFor(kept(paired))).toEqual(ENGINE_OWN_KEYS);
  });

  it("sans session, ou déjumelée (l'adresse reste) : le moteur peut en ouvrir une en direct", () => {
    expect(opens({})).toBe(true);
    expect(opens({ tentacle_server_url: "http://maison" })).toBe(true);
  });

  it("en direct, elle est à lui — même si l'adresse d'un ancien serveur traîne", () => {
    expect(opens({ tentacle_token: "jeton-factice", tentacle_direct_session: DIRECT })).toBe(true);
    expect(opens({ tentacle_token: "jeton-factice", tentacle_server_url: "http://maison", tentacle_direct_session: DIRECT })).toBe(true);
  });

  it("une marque illisible n'en est pas une", () => {
    expect(opens({ tentacle_token: "jeton-factice", tentacle_server_url: "http://maison", tentacle_direct_session: "{" })).toBe(false);
  });
});
