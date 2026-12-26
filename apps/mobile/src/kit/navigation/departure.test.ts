import { describe, expect, it } from "vitest";
import { createDeparture } from "./departure";

function open(hasImage: boolean) {
  let due: (() => void) | null = null;
  const departure = createDeparture((run) => { due = run; return () => { due = null; }; });
  const said: string[] = [];
  departure.then(() => said.push("vol"));
  const giveUp = departure.then(() => said.push("contenu"));
  departure.ask(hasImage);
  return { departure, said, giveUp, late: () => due?.() };
}

describe("l'image ne part que peinte", () => {
  it("elle attend d'être peinte, puis tout part, une seule fois", () => {
    const { departure, said, late } = open(true);
    expect(said).toEqual([]);
    departure.painted();
    expect(said).toEqual(["vol", "contenu"]);
    late();
    departure.painted();
    expect(said).toHaveLength(2);
  });
  it("sans image, tout de suite ; une image muette, au bout du délai", () => {
    expect(open(false).said).toEqual(["vol", "contenu"]);
    const slow = open(true);
    slow.late();
    expect(slow.said).toEqual(["vol", "contenu"]);
  });
  it("on peut y renoncer, et arriver après", () => {
    const { departure, said, giveUp } = open(true);
    giveUp();
    departure.painted();
    departure.then(() => said.push("tard"));
    expect(said).toEqual(["vol", "tard"]);
  });
});
