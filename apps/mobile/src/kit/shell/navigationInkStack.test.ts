import { describe, expect, it } from "vitest";
import { createInkStack } from "./navigationInkStack";

describe("la couleur des boutons de navigation", () => {
  it("suit le dernier arrivé, et revient à celui d'avant quand il part", () => {
    const told: string[] = [];
    const inks = createInkStack((ink) => told.push(ink));
    inks.say("app", "dark");
    inks.say("lecteur", "light");
    inks.leave("lecteur");
    expect(told).toEqual(["dark", "light", "dark"]);
  });

  it("laisse sa place à la scène quand le thème change dessous", () => {
    const told: string[] = [];
    const inks = createInkStack((ink) => told.push(ink));
    inks.say("app", "dark");
    inks.say("lecteur", "light");
    inks.say("app", "light");
    inks.say("app", "dark");
    expect(told).toEqual(["dark", "light"]);
  });

  it("ne redit pas ce que le système sait déjà", () => {
    const told: string[] = [];
    const inks = createInkStack((ink) => told.push(ink));
    inks.say("app", "light");
    inks.say("fiche", "light");
    inks.leave("fiche");
    expect(told).toEqual(["light"]);
  });
});
