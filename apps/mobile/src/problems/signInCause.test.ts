import { describe, expect, it } from "vitest";
import { EngineRefusal, SignInFailure } from "../auth/signInFailure";
import { signInCauseOf } from "./signInCause";

describe("la cause d'une connexion refusée", () => {
  it("ce que le serveur nomme : un compte désactivé, trop d'appareils, trop d'essais, un mot de passe faux", () => {
    const named = (code: string) => signInCauseOf(new SignInFailure(403, { message: "", code }));
    expect([named("account_disabled"), named("account_locked_out"), named("account_outside_schedule"), named("account_max_sessions")])
      .toEqual(["accountDisabled", "accountLockedOut", "accountOutsideSchedule", "accountMaxSessions"]);
    expect(signInCauseOf(new SignInFailure(429, null))).toBe("tooManyAttempts");
    expect(signInCauseOf(new SignInFailure(401, null))).toBe("wrongCredentials");
  });

  it("ce que le moteur dit quand le serveur n'a pas répondu ; un code inconnu reste une phrase", () => {
    const of = (code: string) => signInCauseOf(new EngineRefusal(code));
    expect([of("unreachable"), of("timeout"), of("tls"), of("jellyfin_unavailable"), of("server_unreadable")])
      .toEqual(["serverUnreachable", "serverTimeout", "certificate", "jellyfinUnreachable", "notTentacle"]);
    expect([of("no_core"), of("un_code_de_demain")]).toEqual(["serverUnreachable", "serverUnreachable"]);
  });
});
