import { describe, expect, it } from "vitest";
import { formReach, pageMove, type GatePlace } from "./formReach";

/** Un appareil, clavier ouvert : sa hauteur, ce que l'heure y occupe, et le clavier avec sa barre de suggestions. */
const DEVICES = {
  "iPhone SE": { height: 667, top: 20, keyboard: 260, art: { login: 170, register: 96 } },
  "iPhone 17": { height: 874, top: 62, keyboard: 336, art: { login: 170, register: 122 } },
  "iPhone 17 Pro Max": { height: 956, top: 62, keyboard: 346, art: { login: 170, register: 134 } },
  "Android 411 × 914": { height: 914, top: 52, keyboard: 332, art: { login: 170, register: 128 } },
} as const;
type Device = keyof typeof DEVICES;

/** Les deux formulaires extrêmes, relevés sur l'app depuis le haut du titre : chaque champ, le bas du bouton, la fin. */
const FORMS = {
  login: { fields: [139, 235], buttonBottom: 355, end: 458 },
  register: { fields: [197, 292, 387, 482], buttonBottom: 603, end: 650 },
} as const;

function opened(device: Device, form: keyof typeof FORMS, field = 0) {
  const { height, top, keyboard, art } = DEVICES[device];
  const { fields, buttonBottom, end } = FORMS[form];
  const titleTop = top + art[form];
  const place: GatePlace = {
    content: titleTop + end + 24, view: height - keyboard, top, buttonBottom: titleTop + buttonBottom, fieldTop: titleTop + fields[field]!,
  };
  const y = formReach(place);
  return { y, view: place.view, top, title: titleTop - y, field: place.fieldTop - y, button: place.buttonBottom - y };
}

describe("clavier ouvert, une porte monte juste assez", () => {
  it.each(Object.keys(DEVICES) as Device[])("connexion, %s : le bouton se voit, le titre reste entier sous l'heure", (device) => {
    const { y, title, top, button, view } = opened(device, "login");
    expect(button).toBeLessThanOrEqual(view - 16);
    expect(title).toBeGreaterThan(top);
    // Pas un point de trop : elle ne monte que si le bouton était caché, et s'arrête à lui.
    if (y > 0) expect(button).toBe(view - 16);
  });

  it("Android : la connexion s'ouvre comme on l'a vue, le titre à 211 points", () => {
    expect(Math.round(opened("Android 411 × 914", "login").title)).toBe(211);
  });

  it.each(["iPhone 17", "Android 411 × 914"] as const)("inscription, %s : le bouton se voit encore, le titre passe sous le voile", (device) => {
    const { title, top, button, view, field } = opened(device, "register");
    expect(button).toBe(view - 16);
    expect(title).toBeLessThan(top);
    expect(field).toBeGreaterThanOrEqual(top + 44);
  });

  it("inscription, iPhone SE : le champ où l'on tape l'emporte sur le bouton, et ne touche pas l'heure", () => {
    const first = opened("iPhone SE", "register");
    expect(first.field).toBe(first.top + 44);
    // Au dernier champ, le bouton revient.
    const last = opened("iPhone SE", "register", 3);
    expect(last.button).toBe(last.view - 16);
  });

  it("rien ne bouge quand le bouton se voit déjà, et jamais au-delà de la page", () => {
    expect(formReach({ content: 700, view: 640, top: 24, buttonBottom: 560, fieldTop: 300 })).toBe(0);
    expect(formReach({ content: 500, view: 480, top: 24, buttonBottom: 498, fieldTop: 400 })).toBe(20);
  });
});

describe("ce qui fait bouger une porte", () => {
  const upright = { width: 834, height: 1210 };

  it("la première mise en page ne fait rien monter", () => {
    expect(pageMove({ width: 0, height: 0 }, upright)).toBeNull();
  });

  it("le clavier s'ouvre : elle suit ; il se range : elle reste où elle est", () => {
    expect(pageMove(upright, { width: 834, height: 860 })).toBe("shorter");
    expect(pageMove({ width: 834, height: 860 }, upright)).toBeNull();
  });

  it("tournée clavier ouvert, elle suit dans les deux sens, même quand elle s'allonge", () => {
    const open = { width: 834, height: 860 };
    const flat = { width: 1210, height: 404 };
    expect(pageMove(open, flat)).toBe("turned");
    expect(pageMove(flat, open)).toBe("turned");
  });
});
