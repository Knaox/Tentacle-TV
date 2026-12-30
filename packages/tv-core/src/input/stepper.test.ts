import { describe, expect, it } from "vitest";
import type { RemoteIntent } from "../remote/intents";
import type { SignalPhase } from "../remote/signals";
import { stepperAction, stepperNext } from "./stepper";

const at = (intent: RemoteIntent, phase: SignalPhase | null = "up") => ({ intent, at: 0, signal: { name: "essai", phase, at: 0 } });
/** tvOS annonce l'appui au relâchement ; Android TV à l'enfoncement. */
const RELEASE = { focusMovesBeforeIntent: true, pressOnRelease: true };
const PRESS = { focusMovesBeforeIntent: false, pressOnRelease: false };

describe("la glissière à la télécommande", () => {
  it("une flèche, un glisser : un cran", () => {
    expect(stepperAction(at({ type: "move", direction: "droite" }), RELEASE)).toEqual({ kind: "step", by: 1 });
    expect(stepperAction(at({ type: "swipe", direction: "gauche" }), RELEASE)).toEqual({ kind: "step", by: -1 });
  });

  it("l'enfoncement ne compte pas là où l'appui s'annonce au relâchement", () => {
    expect(stepperAction(at({ type: "move", direction: "droite" }, "down"), RELEASE)).toBeNull();
    expect(stepperAction(at({ type: "move", direction: "droite" }, "down"), PRESS)).toEqual({ kind: "step", by: 1 });
  });

  it("la flèche tenue : des crans jusqu'au relâchement", () => {
    expect(stepperAction(at({ type: "hold", key: "droite", phase: "start" }), RELEASE)).toEqual({ kind: "hold", by: 1 });
    expect(stepperAction(at({ type: "hold", key: "droite", phase: "update" }), RELEASE)).toBeNull();
    expect(stepperAction(at({ type: "hold", key: "droite", phase: "end" }), RELEASE)).toEqual({ kind: "release" });
  });

  it("HAUT, BAS, OK et le reste ne la règlent pas", () => {
    const others: RemoteIntent[] = [
      { type: "move", direction: "haut" }, { type: "swipe", direction: "bas" }, { type: "select" }, { type: "playPause" },
      { type: "hold", key: "select", phase: "start" }, { type: "hold", key: "bas", phase: "start" },
    ];
    for (const intent of others) expect(stepperAction(at(intent), RELEASE)).toBeNull();
  });

  it("elle s'arrête à ses bouts", () => {
    expect(stepperNext(0, -1, 26)).toBe(0);
    expect(stepperNext(25, 1, 26)).toBe(25);
    expect(stepperNext(15, 1, 26)).toBe(16);
  });
});
