import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import type { PlayerReport } from "@tentacle-tv/core/generated/PlayerReport";
import { Teller } from "./teller";

describe("ce que le lecteur raconte", () => {
  let said: PlayerReport[];
  let teller: Teller;
  beforeEach(() => {
    vi.useFakeTimers();
    said = [];
    teller = new Teller((report) => said.push(report));
    teller.open(1, false);
  });
  afterEach(() => vi.useRealTimers());

  it("dit la position quatre fois par seconde au plus, sans en perdre la dernière", () => {
    teller.tell(1, { phase: "ready", started: true, buffering: false });
    said.length = 0;
    for (let ms = 0; ms < 1000; ms += 50) {
      vi.advanceTimersByTime(50);
      teller.tell(1, { positionSeconds: ms / 1000 });
    }
    vi.advanceTimersByTime(300);
    expect(said.length).toBeLessThanOrEqual(5);
    expect(said.at(-1)?.facts?.positionSeconds).toBe(0.95);
  });

  it("dit une pause aussitôt, avec la position du moment", () => {
    teller.tell(1, { phase: "ready", started: true, positionSeconds: 10 });
    said.length = 0;
    teller.tell(1, { positionSeconds: 10.1 });
    teller.tell(1, { paused: true }, { kind: "pauseChanged" });
    expect(said).toHaveLength(1);
    expect(said[0]).toMatchObject({ load: 1, facts: { paused: true, positionSeconds: 10.1 }, notices: [{ kind: "pauseChanged" }] });
  });

  it("date chaque position de l'instant où le lecteur l'a dite, même envoyée plus tard", () => {
    teller.tell(1, { phase: "ready", started: true, positionSeconds: 10 });
    vi.advanceTimersByTime(100);
    const at = Date.now();
    teller.tell(1, { positionSeconds: 10.1 });
    vi.advanceTimersByTime(300);
    expect(said.at(-1)?.facts?.sample).toEqual({ positionSeconds: 10.1, atMs: at });
  });

  it("une position inconnue reste inconnue, jamais zéro", () => {
    teller.tell(1, { phase: "ready" });
    expect(said[0].facts?.positionSeconds).toBeNull();
  });

  it("écarte l'écho de l'ouverture d'avant", () => {
    teller.tell(1, { phase: "ready" });
    teller.open(2, true);
    said.length = 0;
    teller.tell(1, { phase: "failed", fault: { kind: "streamLost" } });
    teller.notice(1, { kind: "firstFrame" });
    expect(said).toHaveLength(0);
    teller.tell(2, { phase: "ready" });
    expect(said[0]).toMatchObject({ load: 2, facts: { paused: true, fault: null } });
  });

  it("ne redit pas une liste de pistes inchangée, et dit la piste qui change", () => {
    const tracks = { audio: [], subtitles: [], audioOn: "1", subtitleOn: { kind: "off" as const }, width: 1920 };
    teller.listed(1, tracks);
    teller.listed(1, { ...tracks });
    expect(said).toHaveLength(1);
    teller.picked(1, { audioOn: "2" });
    expect(said[1].tracks?.audioOn).toBe("2");
  });

  it("se tait une fois la séance fermée", () => {
    teller.tell(1, { positionSeconds: 1 });
    said.length = 0;
    teller.tell(1, { positionSeconds: 2 });
    teller.close();
    vi.advanceTimersByTime(1000);
    teller.tell(1, { phase: "ended" });
    expect(said).toHaveLength(0);
  });
});
