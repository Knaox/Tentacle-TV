import { describe, expect, it } from "vitest";
import {
  PROFILE_CALL_LIMIT_MS,
  SERVER_SILENCE_MS,
  SILENCE_IDLE,
  silenceAsked,
  silenceClosed,
  silenceDueIn,
  silenceRestarted,
  silenceSince,
} from "./serverSilence";

describe("un serveur qui ne répond jamais", () => {
  it("rien de demandé : rien à attendre", () => {
    expect(silenceDueIn(SILENCE_IDLE, 1_000)).toBeNull();
    expect(silenceDueIn(silenceRestarted(SILENCE_IDLE, 500), 1_000)).toBeNull();
  });

  it("une demande sans réponse : le silence compte depuis elle, pas depuis la dernière", () => {
    let state = silenceAsked(SILENCE_IDLE, 1_000);
    state = silenceAsked(state, 20_000);
    expect(silenceDueIn(state, 1_000)).toBe(SERVER_SILENCE_MS);
    expect(silenceDueIn(state, 1_000 + SERVER_SILENCE_MS)).toBe(0);
    expect(silenceDueIn(state, 90_000)).toBe(0);
  });

  it("une demande abandonnée n'est pas une réponse : le silence continue", () => {
    let state = silenceAsked(silenceAsked(SILENCE_IDLE, 0), 100);
    state = silenceClosed(state, 4_000, false);
    expect(silenceSince(state)).toBe(0);
    expect(silenceDueIn(state, SERVER_SILENCE_MS)).toBe(0);
  });

  it("un serveur à quatorze secondes par réponse n'est jamais muet, même quand les demandes font la queue", () => {
    let state = SILENCE_IDLE;
    for (let i = 0; i < 40; i += 1) state = silenceAsked(state, i);
    for (let now = 14_000; now <= 210_000; now += 14_000) {
      expect(silenceDueIn(state, now)).toBeGreaterThan(0);
      state = silenceClosed(state, now, true);
    }
  });

  it("il répondait, puis se tait : le silence compte depuis sa dernière réponse", () => {
    const state = silenceClosed(silenceAsked(silenceAsked(SILENCE_IDLE, 0), 0), 10_000, true);
    expect(silenceDueIn(state, 10_000)).toBe(SERVER_SILENCE_MS);
    expect(silenceDueIn(state, 10_000 + SERVER_SILENCE_MS)).toBe(0);
  });

  it("tout est répondu : plus rien à attendre, et la demande suivante repart de zéro", () => {
    const quiet = silenceClosed(silenceAsked(SILENCE_IDLE, 0), 2_000, true);
    expect(silenceDueIn(quiet, 500_000)).toBeNull();
    expect(silenceDueIn(silenceAsked(quiet, 500_000), 500_000)).toBe(SERVER_SILENCE_MS);
  });

  it("au retour au premier plan, l'attente en cours repart de zéro", () => {
    const state = silenceRestarted(silenceAsked(SILENCE_IDLE, 0), 600_000);
    expect(silenceDueIn(state, 600_000)).toBe(SERVER_SILENCE_MS);
  });

  it("un appel de la Famille laisse vivre un serveur lent, et finit toujours", () => {
    expect(PROFILE_CALL_LIMIT_MS).toBeGreaterThan(2 * 14_000);
    expect(PROFILE_CALL_LIMIT_MS).toBeLessThanOrEqual(30_000);
  });
});
