import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { ANSWER_MS, createGrip, REST_MS } from "./grip";

const later = (run: () => void, ms: number) => {
  const timer = setTimeout(run, ms);
  return () => clearTimeout(timer);
};

describe("qui tient la file", () => {
  beforeEach(() => { vi.useFakeTimers(); });
  afterEach(() => { vi.useRealTimers(); });

  it("personne : une nouvelle file se montre tout de suite", () => {
    const show = vi.fn();
    createGrip(show, later).arrive();
    expect(show).toHaveBeenCalledTimes(1);
  });

  it("un doigt posé : rien ne bouge avant qu'il soit parti, et une seule fois", () => {
    const show = vi.fn();
    const grip = createGrip(show, later);
    grip.take("touch");
    grip.arrive();
    grip.arrive();
    vi.advanceTimersByTime(5_000);
    expect(show).not.toHaveBeenCalled();
    grip.leave("touch");
    vi.advanceTimersByTime(REST_MS);
    expect(show).toHaveBeenCalledTimes(1);
  });

  it("le toucher devient un balayage : la file reste tenue d'un geste à l'autre", () => {
    const show = vi.fn();
    const grip = createGrip(show, later);
    grip.take("touch");
    grip.arrive();
    grip.leave("touch");
    vi.advanceTimersByTime(REST_MS - 1);
    grip.take("swipe");
    vi.advanceTimersByTime(1_000);
    expect(show).not.toHaveBeenCalled();
    grip.leave("swipe");
    vi.advanceTimersByTime(REST_MS);
    expect(show).toHaveBeenCalledTimes(1);
  });

  it("un rangement lâché : la file d'avant ne se montre pas, celle qui répond si, sans attendre", () => {
    const show = vi.fn();
    const grip = createGrip(show, later);
    grip.take("sort");
    grip.arrive();
    grip.leave("sort", true);
    vi.advanceTimersByTime(REST_MS + 10);
    expect(show).not.toHaveBeenCalled();
    grip.arrive();
    expect(show).toHaveBeenCalledTimes(1);
    vi.advanceTimersByTime(ANSWER_MS);
    expect(show).toHaveBeenCalledTimes(1);
  });

  it("sans réponse, ce qu'on avait mis de côté finit par se montrer", () => {
    const show = vi.fn();
    const grip = createGrip(show, later);
    grip.take("sort");
    grip.arrive();
    grip.leave("sort", true);
    vi.advanceTimersByTime(ANSWER_MS);
    expect(show).toHaveBeenCalledTimes(1);
  });

  it("la file se ferme : plus rien ne se montre", () => {
    const show = vi.fn();
    const grip = createGrip(show, later);
    grip.take("touch");
    grip.arrive();
    grip.leave("touch");
    grip.stop();
    vi.advanceTimersByTime(1_000);
    expect(show).not.toHaveBeenCalled();
  });
});
