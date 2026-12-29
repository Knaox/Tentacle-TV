import { expect, it } from "vitest";
import { keepWidgetAsk, takeWidgetAsk, widgetAskOf } from "./widgetLink";

it("le lien d'un widget se lit, se garde, et se prend une fois", () => {
  expect(widgetAskOf("tentacle://octave")).toBeNull();
  expect(widgetAskOf("tentacle://octave/playlist/42")).toBeNull();
  expect(keepWidgetAsk("tentacle://octave-play?playlist=p%2F1")).toBe(true);
  expect(takeWidgetAsk()).toEqual({ kind: "playlist", id: "p/1" });
  expect(takeWidgetAsk()).toBeNull();
});
