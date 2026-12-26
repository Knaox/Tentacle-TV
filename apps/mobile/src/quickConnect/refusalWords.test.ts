import { beforeAll, describe, expect, it } from "vitest";
import { i18n, initI18n } from "@tentacle-tv/shared";
import { approvalText, refusalText } from "./refusalWords";

const t = (key: string, values?: Record<string, string | number>) => String(i18n.t(key as never, values as never));

/** Les refus que `rapide-SURFACE` nomme : ceux du moteur, puis ceux du serveur. */
const CODES = [
  "rapid_bad_code", "rapid_no_server", "rapid_server_unreachable", "rapid_code_unknown", "rapid_code_used", "rapid_key_mismatch",
  "rapid_unavailable", "rapid_disabled", "rapid_account_unavailable", "rapid_rate_limited", "server_error", "other_server",
  "unknown_code", "expired", "already_approved", "personal_session_required", "demo_account", "key_mismatch", "jellyfin_unreachable",
];

describe("un refus se dit en mots", () => {
  beforeAll(() => void initI18n({ lng: "fr" }));

  it("chacun a sa phrase ; le réseau du téléphone, et tout code inconnu, celle du serveur muet", () => {
    for (const code of CODES) expect(refusalText(code, t), code).not.toMatch(/refusals|_/);
    expect(new Set(CODES.map((code) => refusalText(code, t))).size).toBeGreaterThan(CODES.length - 4);
    for (const code of ["network", "timeout", "no_core", "autre"]) expect(refusalText(code, t)).toBe(refusalText("server_error", t));
  });

  it("un compte refusé par Jellyfin garde la phrase de la connexion, avec son nombre", () => {
    expect(approvalText({ outcome: "accountRefused", code: "account_max_sessions", maxSessions: 3 }, t)).toContain("3 appareils");
    expect(approvalText({ outcome: "refused", code: "jellyfin_unreachable" } as never, t)).toBe("Jellyfin ne répond pas. Réessayez dans un instant.");
  });
});
