import { describe, expect, it } from "vitest";
import { isReachable, pullCloses, pullFrame, restingRect, underFrame, zoomFrame, type Rect, type Stage } from "./zoomGeometry";

const stage: Stage = { width: 393, height: 852, corner: 50 };
const card: Rect = { x: 20, y: 300, w: 118, h: 177 };

describe("l'image devient l'écran", () => {
  it("part exactement sur la carte : même place, même taille, même arrondi, image opaque", () => {
    const f = zoomFrame(0, card, 12, 0, 0, stage);
    expect([f.x, f.y]).toEqual([card.x, card.y]);
    expect(f.scale * stage.width).toBeCloseTo(card.w);
    expect((stage.height - f.cut) * f.scale).toBeCloseTo(card.h);
    expect(f.radius * f.scale).toBeCloseTo(12);
    expect(f.lens).toBe(1);
  });
  it("finit plein écran, sans rien couper, l'image partie bien avant", () => {
    const f = zoomFrame(1, card, 12, 0, 0, stage);
    expect(f).toMatchObject({ x: 0, y: 0, scale: 1, cut: 0, lens: 0 });
    expect(zoomFrame(0.48, card, 12, 0, 0, stage).lens).toBe(0);
  });
  it("sur une tablette couchée, l'affiche part entière : ce sont les flancs de la page qui se découpent", () => {
    const pad: Stage = { width: 1194, height: 834, corner: 18 };
    const poster: Rect = { x: 640, y: 370, w: 186, h: 279 };
    const f = zoomFrame(0, poster, 12, 0, 0, pad);
    expect([f.x, f.y]).toEqual([poster.x, poster.y]);
    expect((pad.width - f.trim) * f.scale).toBeCloseTo(poster.w);
    expect((pad.height - f.cut) * f.scale).toBeCloseTo(poster.h);
    expect(f.cut).toBeCloseTo(0);
    expect(zoomFrame(1, poster, 12, 0, 0, pad)).toMatchObject({ scale: 1, cut: 0, trim: 0 });
    // Sur un téléphone debout, rien ne change : la largeur mène, le bas se découpe.
    expect(zoomFrame(0, card, 12, 0, 0, stage).trim).toBeCloseTo(0);
  });
  it("une image plus haute que l'écran ne coupe jamais à l'envers", () => {
    expect(zoomFrame(0, { x: 0, y: 0, w: 393, h: 1200 }, 0, 0, 0, stage).cut).toBe(0);
  });
});

describe("le retour à sa place", () => {
  it("une carte sortie de l'écran, vide ou démontée ne se rejoint pas", () => {
    expect(isReachable(card, stage)).toBe(true);
    expect(isReachable({ ...card, y: -170 }, stage)).toBe(false);
    expect(isReachable({ ...card, y: 820 }, stage)).toBe(false);
    expect(isReachable({ ...card, x: 380 }, stage)).toBe(false);
    expect(isReachable({ ...card, w: 0 }, stage)).toBe(false);
    expect(isReachable(null, stage)).toBe(false);
  });
  it("sans carte, la page redescend sous l'écran", () => {
    expect(restingRect(stage).y).toBe(stage.height);
  });
});

describe("tirer", () => {
  const open = { p: 1, driftX: 0, driftY: 0 };
  it("vers le bas, la page suit le doigt et rétrécit", () => {
    const f = pullFrame("zoom", false, 10, 200, open, stage);
    expect(f.p).toBeLessThan(1);
    expect(f.driftY).toBeCloseTo(68);
    expect(f.driftX).toBeCloseTo(8);
  });
  it("reprend une ouverture en cours où elle en est", () => {
    const f = pullFrame("zoom", false, 0, 0, { p: 0.4, driftX: 3, driftY: 5 }, stage);
    expect(f).toEqual({ p: 0.4, driftX: 3, driftY: 5 });
  });
  it("une page qui monte ou qui glisse reste sur son axe, collée au doigt", () => {
    expect(pullFrame("rise", false, 90, 426, open, stage)).toEqual({ p: 0.5, driftX: 0, driftY: 0 });
    expect(pullFrame("slide", true, 196.5, 40, open, stage)).toEqual({ p: 0.5, driftX: 0, driftY: 0 });
  });
  it("vers le haut ou vers la gauche, rien ne dépasse", () => {
    expect(pullFrame("rise", false, 0, -300, open, stage).p).toBe(1);
    expect(pullFrame("slide", true, -300, 0, open, stage).p).toBe(1);
  });
  it("se referme sur l'élan ou sur la distance, jamais quand le doigt remonte", () => {
    expect(pullCloses(0.95, 500)).toBe(true);
    expect(pullCloses(0.7, 0)).toBe(true);
    expect(pullCloses(0.7, -200)).toBe(false);
    expect(pullCloses(0.9, 100)).toBe(false);
  });
});

describe("l'écran du dessous", () => {
  it("recule selon le mouvement et ne bouge pas sous un fondu", () => {
    expect(underFrame(1, "zoom", stage)).toEqual({ x: 0, scale: 0.95, shade: 0.55 });
    expect(underFrame(1, "slide", stage).x).toBeCloseTo(-110.04);
    expect(underFrame(1, "fade", stage)).toEqual({ x: 0, scale: 1, shade: 0 });
    expect(underFrame(1.02, "zoom", stage).scale).toBe(0.95);
  });
});
