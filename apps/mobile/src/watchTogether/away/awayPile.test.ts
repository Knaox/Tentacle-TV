import { describe, expect, it } from "vitest";
import type { WtChatMessage } from "@tentacle-tv/core/generated/WtChatMessage";
import type { WtReactionBurst } from "@tentacle-tv/core/generated/WtReactionBurst";
import { EMPTY_PILE, cleared, pile } from "./awayPile";

const said = (id: string, userId = "malo", text = "J'arrive"): WtChatMessage => ({ id, userId, username: "Malo", text, at: 0 });
const burst = (lastKey: string, count: number, userId = "malo"): WtReactionBurst => ({ id: `${userId}|emoji:🔥`, username: "Malo", emoji: "🔥", count, lastKey, lane: 0 });
const heard = (toasts: WtChatMessage[], bursts: WtReactionBurst[] = []) => ({ toasts, bursts });

describe("les messages du groupe hors du film", () => {
  it("un message se montre, le suivant prend sa place et le range dessous", () => {
    const one = pile(EMPTY_PILE, heard([said("1")]), "moi", true);
    expect(one).toMatchObject({ note: { key: "1", text: "J'arrive" }, under: 0 });
    const two = pile(one, heard([said("1"), said("2", "ines", "Moi aussi")]), "moi", true);
    expect(two).toMatchObject({ note: { key: "2", text: "Moi aussi" }, under: 1 });
  });

  it("le même état redit ne change rien", () => {
    const one = pile(EMPTY_PILE, heard([said("1")]), "moi", true);
    expect(pile(one, heard([said("1")]), "moi", true)).toMatchObject({ note: { key: "1" }, under: 0 });
  });

  it("plusieurs d'un coup : le dernier se lit, les autres se comptent", () => {
    expect(pile(EMPTY_PILE, heard([said("1"), said("2"), said("3")]), "moi", true)).toMatchObject({ note: { key: "3" }, under: 2 });
  });

  it("une rafale nourrit SA nouvelle, elle ne compte pas dix messages", () => {
    const one = pile(EMPTY_PILE, heard([], [burst("a", 1)]), "moi", true);
    const more = pile(one, heard([], [burst("b", 4)]), "moi", true);
    expect(more).toMatchObject({ note: { emoji: "🔥", times: 4, userId: "malo" }, under: 0 });
  });

  it("une rafale par-dessus un message le garde compté", () => {
    const one = pile(EMPTY_PILE, heard([said("1")]), "moi", true);
    const two = pile(one, heard([said("1")], [burst("a", 1)]), "moi", true);
    expect(two).toMatchObject({ note: { emoji: "🔥" }, under: 1 });
    expect(pile(two, heard([said("1")], [burst("b", 2)]), "moi", true)).toMatchObject({ note: { times: 2 }, under: 1 });
  });

  it("jamais les miennes", () => {
    expect(pile(EMPTY_PILE, heard([said("1", "moi")], [burst("a", 1, "moi")]), "moi", true).note).toBeNull();
  });

  it("dans Octave ou pendant une saisie : rien, et rien après coup", () => {
    const quiet = pile(EMPTY_PILE, heard([said("1")]), "moi", false);
    expect(quiet.note).toBeNull();
    expect(pile(quiet, heard([said("1")]), "moi", true).note).toBeNull();
    expect(pile(quiet, heard([said("1"), said("2")]), "moi", true)).toMatchObject({ note: { key: "2" }, under: 0 });
  });

  it("poussé ou expiré, il ne revient pas", () => {
    const one = pile(EMPTY_PILE, heard([said("1")]), "moi", true);
    expect(pile(cleared(one), heard([said("1")]), "moi", true).note).toBeNull();
  });
});
