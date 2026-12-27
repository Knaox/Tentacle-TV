import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { inOneGo, NEWS_REST_MS } from "./inOneGo";

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

function reader(front = true) {
  const read = vi.fn(async () => undefined);
  return { read, tell: inOneGo(read, () => front) };
}

describe("une relecture pour vingt nouvelles", () => {
  it("la première se montre tout de suite, les dix-neuf autres ensemble", async () => {
    const { read, tell } = reader();
    tell();
    expect(read).toHaveBeenCalledTimes(1);
    for (let title = 1; title < 20; title += 1) {
      await vi.advanceTimersByTimeAsync(10);
      tell();
    }
    expect(read).toHaveBeenCalledTimes(1);
    await vi.advanceTimersByTimeAsync(NEWS_REST_MS);
    expect(read).toHaveBeenCalledTimes(2);
    await vi.advanceTimersByTimeAsync(NEWS_REST_MS * 4);
    expect(read).toHaveBeenCalledTimes(2);
  });

  it("une nouvelle tombée pendant une relecture en refait une derrière : la dernière a toujours raison", async () => {
    let finish = (): void => undefined;
    const read = vi.fn(() => new Promise<void>((resolve) => { finish = resolve; }));
    const tell = inOneGo(read, () => true);
    tell();
    tell();
    finish();
    await vi.advanceTimersByTimeAsync(NEWS_REST_MS);
    expect(read).toHaveBeenCalledTimes(2);
  });

  it("app derrière, rien n'attend ; une relecture refusée n'arrête pas les suivantes", async () => {
    const { read, tell } = reader(false);
    read.mockRejectedValueOnce(new Error("base fermée"));
    tell();
    await vi.advanceTimersByTimeAsync(0);
    tell();
    expect(read).toHaveBeenCalledTimes(2);
  });
});
