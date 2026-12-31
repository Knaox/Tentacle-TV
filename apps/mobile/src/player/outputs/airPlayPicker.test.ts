import { describe, expect, it, vi } from "vitest";
import { pickerOf } from "./airPlayPicker";

describe("la liste des récepteurs AirPlay", () => {
  it("n'envoie rien au natif, même quand le bouton lui donne l'évènement du doigt", () => {
    const showPicker = vi.fn();
    const pick = pickerOf({ showPicker }) as (...given: unknown[]) => void;
    pick({ nativeEvent: {} });
    expect(showPicker.mock.calls).toEqual([[]]);
  });

  it("n'offre rien sans le module natif", () => {
    expect(pickerOf(undefined)).toBeNull();
  });
});
