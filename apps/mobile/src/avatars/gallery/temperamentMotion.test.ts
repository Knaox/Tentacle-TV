import { describe, expect, it } from "vitest";
import { AVATAR_CHARACTERS } from "@tentacle-tv/shared";
import { motionOf, restOf } from "./temperamentMotion";

describe("le tempérament en geste", () => {
  it("chaque personnage a le sien, qui finit au repos et ne dure pas", () => {
    for (const { temperament } of AVATAR_CHARACTERS) {
      const motion = motionOf(temperament);
      expect(motion.values.at(-1)).toBe(restOf(motion.property));
      expect(motion.values.length * motion.stepMs).toBeLessThanOrEqual(800);
    }
  });

  it("un tempérament inconnu flotte", () => {
    expect(motionOf("spin")).toBe(motionOf("float"));
  });
});
