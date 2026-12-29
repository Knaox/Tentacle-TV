import { createCoreDoor, type CoreHabit } from "@tentacle-tv/core";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { getCoreDoorState, onCoreDoorReady, provideCoreDoor, whenCoreDoorSettled } from "./coreDoorStore";

const habit = (start: () => Promise<number>): CoreHabit => ({ start, dispatch: async () => "{}", subscribe: () => undefined });

beforeEach(() => {
  vi.useFakeTimers();
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
});
afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

describe("le démarrage du moteur, tel que l'app le voit", () => {
  it("« Réessayer » après un échec ouvre la porte, et ceux qui l'attendaient s'y branchent", async () => {
    const codes = [2, 0];
    const door = createCoreDoor(habit(async () => codes.shift() ?? 1));
    const attached = vi.fn();
    const off = onCoreDoorReady(attached);
    expect(await provideCoreDoor(door)).toBeNull();
    expect(getCoreDoorState()).toMatchObject({ status: "failed", failure: "storage" });
    expect(attached).not.toHaveBeenCalled();
    expect(await provideCoreDoor(door)).toBe(door);
    expect(getCoreDoorState().status).toBe("ready");
    expect(attached.mock.calls).toEqual([[door]]);
    off();
  });

  it("un téléphone à bout de souffle : tenu pour en échec, il finit par démarrer et la porte s'ouvre", async () => {
    let started: (code: number) => void = () => undefined;
    const door = createCoreDoor(habit(() => new Promise((resolve) => { started = resolve; })));
    const settled = provideCoreDoor(door, undefined, 1_000);
    await vi.advanceTimersByTimeAsync(1_000);
    expect(await settled).toBeNull();
    expect(getCoreDoorState().status).toBe("failed");
    started(0);
    await vi.advanceTimersByTimeAsync(0);
    expect(getCoreDoorState().status).toBe("ready");
    expect(await whenCoreDoorSettled()).toBe(door);
  });
});
