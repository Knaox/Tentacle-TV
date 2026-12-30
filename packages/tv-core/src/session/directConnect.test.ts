import { describe, expect, it } from "vitest";
import { directLoginError, directServerError, parseDirectSession } from "./directConnect";

describe("la marque d'une session directe", () => {
  it("se lit, ou ne vaut rien", () => {
    expect(parseDirectSession('{"baseUrl":"http://salon:8096","deviceId":"d1"}')).toEqual({ baseUrl: "http://salon:8096", deviceId: "d1" });
    expect(parseDirectSession('{"baseUrl":"http://salon:8096"}')).toEqual({ baseUrl: "http://salon:8096", deviceId: null });
    for (const raw of [null, "", "{", "null", '{"baseUrl":""}', '{"deviceId":"d1"}']) expect(parseDirectSession(raw), String(raw)).toBeNull();
  });
});

describe("un refus du moteur", () => {
  it("prend les mots de l'écran des identifiants", () => {
    expect(directLoginError("invalid_credentials")).toBe("invalidCredentials");
    expect(directLoginError("account_refused")).toBe("accountRefused");
    expect(directLoginError("jellyfin_unavailable")).toBe("jellyfinUnreachable");
    expect(directLoginError("timeout")).toBe("connectionTimeout");
    for (const code of ["unreachable", "tls", "transport"]) expect(directLoginError(code)).toBe("cannotReachServer");
    expect(directLoginError("un_code_neuf")).toBe("serverError");
  });

  it("ou ceux de l'écran du serveur : quelqu'un répond, tout se tait, l'adresse n'en est pas une", () => {
    const tried = (...causes: (string | null)[]) => directServerError({ tried: causes.map((cause) => ({ cause })) });
    expect(tried("timeout", "not_jellyfin")).toBe("apiNotFound");
    expect(tried("timeout", "timeout")).toBe("connectionTimeout");
    expect(tried("timeout", "unreachable")).toBe("cannotReachServer");
    expect(tried()).toBe("cannotReachServer");
    expect(directServerError({ refused: "invalid_url" })).toBe("invalidUrl");
    expect(directServerError({ refused: "no_core" })).toBe("serverNotFoundRetry");
  });
});
