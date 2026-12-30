import { describe, expect, it } from "vitest";

import { artMark, flightHome, flightPose } from "./pageFlight";

const SCREEN = { x: 0, y: 0, width: 1920, height: 1080 };

describe("l'envol d'une affiche", () => {
  it("couvre la carte d'un seul agrandissement, et coupe ce qui dépasse", () => {
    // Une affiche 280 × 420 : l'image large la couvre par la hauteur, ses côtés sortent.
    const pose = flightPose({ x: 168, y: 600, width: 280, height: 420 }, SCREEN);
    expect(pose.scale).toBeCloseTo(420 / 1080);
    expect(pose.cutY).toBeCloseTo(0);
    expect((1920 - 2 * pose.cutX) * pose.scale).toBeCloseTo(280);
    // Elle est centrée sur la carte.
    expect(960 + pose.dx).toBeCloseTo(168 + 140);
    expect(540 + pose.dy).toBeCloseTo(600 + 210);
  });

  it("une vignette du même format n'est pas coupée", () => {
    const pose = flightPose({ x: 0, y: 0, width: 320, height: 180 }, SCREEN);
    expect(pose.cutX).toBeCloseTo(0);
    expect(pose.cutY).toBeCloseTo(0);
  });

  it("dit au natif où rentrer, en points entiers", () => {
    expect(artMark({ x: 168.4, y: 600.6, width: 280, height: 420 })).toBe("page:art:168,601,280,420");
  });

  it("rentre dans sa carte ; une fiche qui en remplace une autre, dans la carte de celle-ci", () => {
    const own = { x: 168, y: 600, width: 280, height: 420 };
    const first = { x: 472, y: 164, width: 280, height: 420 };
    expect(flightHome(own)).toBe(own);
    expect(flightHome(own, first)).toBe(first);
    expect(flightHome(null, first)).toBe(first);
    expect(flightHome(own, null)).toBeNull();
    expect(flightHome(null)).toBeNull();
  });
});
