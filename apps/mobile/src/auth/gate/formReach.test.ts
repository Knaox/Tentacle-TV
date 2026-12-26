import { expect, it } from "vitest";
import { formReach } from "./formReach";

it("clavier ouvert, la page va jusqu'au bout : le bouton est sous le pouce", () => {
  expect(formReach({ content: 850, view: 560, fieldTop: 520 })).toBe(290);
});

it("sur un petit écran, le champ où l'on tape l'emporte sur le bouton", () => {
  expect(formReach({ content: 900, view: 330, fieldTop: 420 })).toBe(376);
});

it("rien à faire défiler quand tout tient, ni au-dessus du haut", () => {
  expect(formReach({ content: 500, view: 560, fieldTop: 300 })).toBe(0);
  expect(formReach({ content: 900, view: 330, fieldTop: 20 })).toBe(0);
});
