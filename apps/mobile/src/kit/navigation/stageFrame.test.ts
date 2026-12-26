import { describe, expect, it } from "vitest";
import type { View } from "react-native";
import { measureOnStage, stageGround } from "./stageFrame";

const at = (x: number, y: number, w: number, h: number) => ({ measureInWindow: (say: (...r: number[]) => void) => say(x, y, w, h) }) as unknown as View;

describe("une vue se mesure depuis le coin de la pile", () => {
  it("Android retire la barre d'état à l'une comme à l'autre : la place est la vraie", () => {
    const leave = stageGround(at(0, -54, 412, 915));
    expect(measureOnStage(at(290, 316, 120, 180))).toEqual({ x: 290, y: 370, w: 120, h: 180 });
    leave();
  });
  it("iOS compte depuis le haut du verre : rien ne change ; sans vue ni pile, rien ne casse", () => {
    const leave = stageGround(at(0, 0, 402, 874));
    expect(measureOnStage(at(290, 370, 120, 180))).toEqual({ x: 290, y: 370, w: 120, h: 180 });
    expect(measureOnStage(null)).toBeNull();
    leave();
    expect(measureOnStage(at(1, 2, 3, 4))).toEqual({ x: 1, y: 2, w: 3, h: 4 });
  });
});
